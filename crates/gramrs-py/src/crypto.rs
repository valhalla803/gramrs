//! Complete Pure-Rust Cryptography Suite (`gramrs.crypto`).
//!
//! Zero OpenSSL, zero C/C++ dependencies — compiles cleanly across all 10 platforms
//! (Linux, musllinux, Windows x64/ARM64, macOS Intel/Apple Silicon, Android ARM64 Termux).
//!
//! Powered by audited Pure-Rust libraries (RustCrypto, dalek-cryptography, BLAKE3, x509-parser):
//! - AEAD & Symmetric: `AesGcm` (128/256), `ChaCha20Poly1305`, `XChaCha20Poly1305`, `SecretBox`,
//!   `Fernet` (100% wire-compatible with `cryptography.fernet`), `AesCbc` (PKCS#7), `AesCtr`
//! - Asymmetric: `RsaPrivateKey`/`RsaPublicKey` (OAEP, PSS, PKCS#1 v1.5, PEM/DER),
//!   `P256PrivateKey`/`P256PublicKey` (ECDSA + ECDH + PEM), `Secp256k1PrivateKey`/`Secp256k1PublicKey`,
//!   `Ed25519PrivateKey`/`Ed25519PublicKey`, `X25519PrivateKey`/`X25519PublicKey`
//! - X.509 Certificates: `generate_self_signed_cert`, `parse_x509_cert`
//! - Password Hashing & KDFs: `argon2_hash`/`argon2_verify`, `bcrypt_hash`/`bcrypt_verify`,
//!   `scrypt_kdf`, `pbkdf2_sha256`/`pbkdf2_sha512`, `hkdf_sha256`/`hkdf_sha512`, `blake3_derive_key`
//! - Streaming & One-Shot Digests + MACs: `Hasher` (chunked `.update()`), `sha256`/`384`/`512`/`1`,
//!   `sha3_256`/`sha3_512`, `blake2b`/`blake2s`, `blake3`/`blake3_keyed`, `md5`,
//!   `hmac_sha256`/`512`/`1`, `hmac_verify`, `constant_time_eq`
//! - JWT: `jwt_encode` / `jwt_decode` (HS256, HS512, EdDSA, RS256, ES256)
//! - Telegram Auth: `verify_webapp_init_data`, `verify_login_widget`
//! - CSPRNG & Encodings: `random_bytes`, `token_hex`, `token_urlsafe`, Base64 / Base64URL / Hex

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use aes::cipher::block_padding::Pkcs7;
use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit, StreamCipher};
use aes::{Aes128, Aes192, Aes256};
use aes_gcm::aead::{AeadInPlace, KeyInit};
use aes_gcm::{Aes128Gcm, Aes256Gcm, Nonce as AesNonce, Tag as AesTag};
use argon2::password_hash::rand_core::OsRng as ArgonOsRng;
use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use base64::engine::general_purpose::{STANDARD as B64_STD, URL_SAFE as B64_URL_PAD, URL_SAFE_NO_PAD as B64_URL};
use base64::Engine as _;
use blake2::{Blake2b512, Blake2s256};
use chacha20poly1305::{ChaCha20Poly1305 as RustChaCha, Nonce as ChaChaNonce, Tag as ChaChaTag, XChaCha20Poly1305 as RustXChaCha, XNonce};
use ed25519_dalek::{Signature as EdSig, Signer as _, SigningKey as EdSigningKey, Verifier as _, VerifyingKey as EdVerifyingKey};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use k256::ecdsa::{Signature as K256Sig, SigningKey as K256Sign, VerifyingKey as K256Verify};
use ::md5::Md5;
use p256::ecdsa::{Signature as P256Sig, SigningKey as P256Sign, VerifyingKey as P256Verify};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyAny, PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString};
use rand::rngs::OsRng;
use rand::RngCore;
use rsa::pkcs1::{DecodeRsaPrivateKey, DecodeRsaPublicKey};
use rsa::pkcs1v15::{
    Signature as RsaPkcs1Sig, SigningKey as RsaPkcs1SigningKey, VerifyingKey as RsaPkcs1VerifyingKey,
};
use rsa::pkcs8::{DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey, LineEnding};
use rsa::pss::{BlindedSigningKey as RsaPssSigningKey, Signature as RsaPssSig, VerifyingKey as RsaPssVerifyingKey};
use rsa::signature::{RandomizedSigner as _, SignatureEncoding as _};
use rsa::traits::PublicKeyParts;
use rsa::{Oaep, RsaPrivateKey as RustRsaPriv, RsaPublicKey as RustRsaPub};
use ::sha1::Sha1;
use sha2::{Digest, Sha256, Sha384, Sha512};
use sha3::{Sha3_256, Sha3_512};
use subtle::ConstantTimeEq;
use x25519_dalek::{PublicKey as RustX25519Pub, StaticSecret};

pyo3::create_exception!(gramrs.crypto, CryptoError, PyValueError);

type HmacSha256 = Hmac<Sha256>;
type HmacSha512 = Hmac<Sha512>;
type HmacSha1 = Hmac<Sha1>;

type Aes128CbcEnc = cbc::Encryptor<Aes128>;
type Aes128CbcDec = cbc::Decryptor<Aes128>;
type Aes192CbcEnc = cbc::Encryptor<Aes192>;
type Aes192CbcDec = cbc::Decryptor<Aes192>;
type Aes256CbcEnc = cbc::Encryptor<Aes256>;
type Aes256CbcDec = cbc::Decryptor<Aes256>;

type Aes128Ctr = ctr::Ctr128BE<Aes128>;
type Aes192Ctr = ctr::Ctr128BE<Aes192>;
type Aes256Ctr = ctr::Ctr128BE<Aes256>;

const MAX_CLOCK_SKEW: u64 = 60;
const GIL_RELEASE_AEAD: usize = 4096;
const GIL_RELEASE_HASH: usize = 16_384;
const MAX_RANDOM_LEN: usize = 64 * 1024 * 1024;

fn crypto_err(msg: impl std::fmt::Display) -> PyErr {
    CryptoError::new_err(msg.to_string())
}

fn trim_b64_pad(mut b: &[u8]) -> &[u8] {
    while let Some((&b'=', rest)) = b.split_last() {
        b = rest;
    }
    b
}

fn with_bytes_like<R, F: FnOnce(&[u8]) -> R>(obj: &Bound<'_, PyAny>, f: F) -> PyResult<R> {
    if let Ok(pb) = obj.cast::<PyBytes>() {
        return Ok(f(pb.as_bytes()));
    }
    let owned = extract_bytes_like(obj)?;
    Ok(f(&owned))
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn fill_random(len: usize) -> Vec<u8> {
    let mut buf = vec![0u8; len];
    OsRng.fill_bytes(&mut buf);
    buf
}

fn extract_bytes_like(obj: &Bound<'_, PyAny>) -> PyResult<Vec<u8>> {
    if let Ok(b) = obj.extract::<Vec<u8>>() {
        Ok(b)
    } else if let Ok(s) = obj.extract::<String>() {
        Ok(s.into_bytes())
    } else {
        Err(crypto_err("expected bytes or str"))
    }
}

fn json_to_py(py: Python<'_>, val: &serde_json::Value) -> PyResult<Py<PyAny>> {
    match val {
        serde_json::Value::Null => Ok(py.None()),
        serde_json::Value::Bool(b) => Ok(PyBool::new(py, *b).to_owned().into_any().unbind()),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(i.into_pyobject(py)?.into_any().unbind())
            } else if let Some(u) = n.as_u64() {
                Ok(u.into_pyobject(py)?.into_any().unbind())
            } else if let Some(f) = n.as_f64() {
                Ok(f.into_pyobject(py)?.into_any().unbind())
            } else {
                Ok(py.None())
            }
        }
        serde_json::Value::String(s) => Ok(s.into_pyobject(py)?.into_any().unbind()),
        serde_json::Value::Array(arr) => {
            let list = PyList::empty(py);
            for item in arr {
                list.append(json_to_py(py, item)?)?;
            }
            Ok(list.into_any().unbind())
        }
        serde_json::Value::Object(map) => {
            let dict = PyDict::new(py);
            for (k, v) in map {
                dict.set_item(k, json_to_py(py, v)?)?;
            }
            Ok(dict.into_any().unbind())
        }
    }
}

fn py_to_json(obj: &Bound<'_, PyAny>) -> PyResult<serde_json::Value> {
    if obj.is_none() {
        return Ok(serde_json::Value::Null);
    }
    if obj.is_instance_of::<PyBool>() {
        return Ok(serde_json::Value::Bool(obj.extract::<bool>()?));
    }
    if obj.is_instance_of::<PyInt>() {
        if let Ok(i) = obj.extract::<i64>() {
            return Ok(serde_json::Value::Number(i.into()));
        }
        if let Ok(u) = obj.extract::<u64>() {
            return Ok(serde_json::Value::Number(u.into()));
        }
    }
    if obj.is_instance_of::<PyFloat>() {
        let f = obj.extract::<f64>()?;
        let n = serde_json::Number::from_f64(f)
            .ok_or_else(|| crypto_err("non-finite float cannot be serialized to JSON"))?;
        return Ok(serde_json::Value::Number(n));
    }
    if obj.is_instance_of::<PyString>() {
        return Ok(serde_json::Value::String(obj.extract::<String>()?));
    }
    if let Ok(list) = obj.cast::<PyList>() {
        let mut arr = Vec::with_capacity(list.len());
        for item in list.iter() {
            arr.push(py_to_json(&item)?);
        }
        return Ok(serde_json::Value::Array(arr));
    }
    if let Ok(dict) = obj.cast::<PyDict>() {
        let mut map = serde_json::Map::new();
        for (k, v) in dict.iter() {
            let key = k.extract::<String>()?;
            map.insert(key, py_to_json(&v)?);
        }
        return Ok(serde_json::Value::Object(map));
    }
    Err(crypto_err(format!(
        "unsupported JSON value type: {}",
        obj.get_type().name()?
    )))
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (
                    (bytes[i + 1] as char).to_digit(16),
                    (bytes[i + 2] as char).to_digit(16),
                ) {
                    out.push(((h << 4) | l) as u8);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

// ─── 1. Symmetric Ciphers (AEAD + AES-CBC + AES-CTR + Fernet + SecretBox) ───

#[derive(Clone)]
enum AesGcmInner {
    Aes128(Aes128Gcm),
    Aes256(Aes256Gcm),
}

impl AesGcmInner {
    #[inline]
    fn encrypt_detached(&self, nonce: &[u8], aad: &[u8], buf: &mut [u8]) -> Result<AesTag, ()> {
        let n = AesNonce::from_slice(nonce);
        match self {
            AesGcmInner::Aes128(c) => c.encrypt_in_place_detached(n, aad, buf).map_err(|_| ()),
            AesGcmInner::Aes256(c) => c.encrypt_in_place_detached(n, aad, buf).map_err(|_| ()),
        }
    }
    #[inline]
    fn decrypt_detached(&self, nonce: &[u8], aad: &[u8], buf: &mut [u8], tag: &AesTag) -> Result<(), ()> {
        let n = AesNonce::from_slice(nonce);
        match self {
            AesGcmInner::Aes128(c) => c.decrypt_in_place_detached(n, aad, buf, tag).map_err(|_| ()),
            AesGcmInner::Aes256(c) => c.decrypt_in_place_detached(n, aad, buf, tag).map_err(|_| ()),
        }
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct AesGcm {
    inner: AesGcmInner,
}

#[pymethods]
impl AesGcm {
    #[new]
    pub fn new(key: &[u8]) -> PyResult<Self> {
        match key.len() {
            16 => {
                let k: [u8; 16] = key.try_into().map_err(|_| crypto_err("invalid key"))?;
                Ok(Self { inner: AesGcmInner::Aes128(Aes128Gcm::new(&k.into())) })
            }
            32 => {
                let k: [u8; 32] = key.try_into().map_err(|_| crypto_err("invalid key"))?;
                Ok(Self { inner: AesGcmInner::Aes256(Aes256Gcm::new(&k.into())) })
            }
            n => Err(crypto_err(format!("AesGcm key must be 16 or 32 bytes, got {n}"))),
        }
    }

    #[staticmethod]
    #[pyo3(signature = (bits=256))]
    pub fn generate_key<'py>(py: Python<'py>, bits: usize) -> PyResult<Bound<'py, PyBytes>> {
        let len = match bits {
            128 => 16,
            256 => 32,
            _ => return Err(crypto_err("bits must be 128 or 256")),
        };
        Ok(PyBytes::new(py, &fill_random(len)))
    }

    #[pyo3(signature = (plaintext, nonce, aad=None))]
    pub fn encrypt<'py>(&self, py: Python<'py>, plaintext: &[u8], nonce: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        let nonce_arr: [u8; 12] = nonce.try_into().map_err(|_| crypto_err("AES-GCM nonce must be exactly 12 bytes"))?;
        let ad = aad.unwrap_or(&[]);
        let inner = &self.inner;
        PyBytes::new_with(py, plaintext.len() + 16, |buf| {
            let (ct, tag_slot) = buf.split_at_mut(plaintext.len());
            ct.copy_from_slice(plaintext);
            let tag = if plaintext.len() >= GIL_RELEASE_AEAD {
                py.detach(|| inner.encrypt_detached(&nonce_arr, ad, ct))
            } else {
                inner.encrypt_detached(&nonce_arr, ad, ct)
            }
            .map_err(|_| crypto_err("AES-GCM encryption failed"))?;
            tag_slot.copy_from_slice(tag.as_slice());
            Ok(())
        })
    }

    #[pyo3(signature = (ciphertext, nonce, aad=None))]
    pub fn decrypt<'py>(&self, py: Python<'py>, ciphertext: &[u8], nonce: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        let nonce_arr: [u8; 12] = nonce.try_into().map_err(|_| crypto_err("AES-GCM nonce must be exactly 12 bytes"))?;
        if ciphertext.len() < 16 {
            return Err(crypto_err("AES-GCM authentication failed"));
        }
        let ad = aad.unwrap_or(&[]);
        let pt_len = ciphertext.len() - 16;
        let (ct_in, tag_in) = ciphertext.split_at(pt_len);
        let tag = AesTag::from_slice(tag_in);
        let inner = &self.inner;
        PyBytes::new_with(py, pt_len, |buf| {
            buf.copy_from_slice(ct_in);
            if pt_len >= GIL_RELEASE_AEAD {
                py.detach(|| inner.decrypt_detached(&nonce_arr, ad, buf, tag))
            } else {
                inner.decrypt_detached(&nonce_arr, ad, buf, tag)
            }
            .map_err(|_| crypto_err("AES-GCM authentication failed"))?;
            Ok(())
        })
    }

    #[pyo3(signature = (plaintext, aad=None))]
    pub fn seal<'py>(&self, py: Python<'py>, plaintext: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        let ad = aad.unwrap_or(&[]);
        let inner = &self.inner;
        PyBytes::new_with(py, 12 + plaintext.len() + 16, |buf| {
            let (nonce_slot, rest) = buf.split_at_mut(12);
            OsRng.fill_bytes(nonce_slot);
            let (ct, tag_slot) = rest.split_at_mut(plaintext.len());
            ct.copy_from_slice(plaintext);
            let tag = if plaintext.len() >= GIL_RELEASE_AEAD {
                py.detach(|| inner.encrypt_detached(nonce_slot, ad, ct))
            } else {
                inner.encrypt_detached(nonce_slot, ad, ct)
            }
            .map_err(|_| crypto_err("AES-GCM seal failed"))?;
            tag_slot.copy_from_slice(tag.as_slice());
            Ok(())
        })
    }

    #[pyo3(signature = (sealed, aad=None))]
    pub fn open<'py>(&self, py: Python<'py>, sealed: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        if sealed.len() < 28 {
            return Err(crypto_err("sealed ciphertext is too short"));
        }
        self.decrypt(py, &sealed[12..], &sealed[..12], aad)
    }
}

/// AES-128 / AES-192 / AES-256 in CBC mode with PKCS#7 padding (`aes` + `cbc`).
#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct AesCbc {
    key: Vec<u8>,
}

#[pymethods]
impl AesCbc {
    #[new]
    pub fn new(key: &[u8]) -> PyResult<Self> {
        if !matches!(key.len(), 16 | 24 | 32) {
            return Err(crypto_err("AesCbc key must be 16, 24, or 32 bytes"));
        }
        Ok(Self { key: key.to_vec() })
    }

    #[staticmethod]
    #[pyo3(signature = (bits=256))]
    pub fn generate_key<'py>(py: Python<'py>, bits: usize) -> PyResult<Bound<'py, PyBytes>> {
        let len = match bits {
            128 => 16,
            192 => 24,
            256 => 32,
            _ => return Err(crypto_err("bits must be 128, 192, or 256")),
        };
        Ok(PyBytes::new(py, &fill_random(len)))
    }

    pub fn encrypt<'py>(&self, py: Python<'py>, plaintext: &[u8], iv: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        if iv.len() != 16 {
            return Err(crypto_err("AES-CBC IV must be exactly 16 bytes"));
        }
        let (key, pt, iv_v) = (self.key.clone(), plaintext.to_vec(), iv.to_vec());
        let out = py.detach(move || match key.len() {
            16 => Aes128CbcEnc::new_from_slices(&key, &iv_v)
                .map(|c| c.encrypt_padded_vec_mut::<Pkcs7>(&pt))
                .map_err(|_| "AES-128-CBC init failed"),
            24 => Aes192CbcEnc::new_from_slices(&key, &iv_v)
                .map(|c| c.encrypt_padded_vec_mut::<Pkcs7>(&pt))
                .map_err(|_| "AES-192-CBC init failed"),
            32 => Aes256CbcEnc::new_from_slices(&key, &iv_v)
                .map(|c| c.encrypt_padded_vec_mut::<Pkcs7>(&pt))
                .map_err(|_| "AES-256-CBC init failed"),
            _ => Err("invalid key size"),
        });
        Ok(PyBytes::new(py, &out.map_err(crypto_err)?))
    }

    pub fn decrypt<'py>(&self, py: Python<'py>, ciphertext: &[u8], iv: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        if iv.len() != 16 {
            return Err(crypto_err("AES-CBC IV must be exactly 16 bytes"));
        }
        let (key, ct, iv_v) = (self.key.clone(), ciphertext.to_vec(), iv.to_vec());
        let out = py.detach(move || match key.len() {
            16 => Aes128CbcDec::new_from_slices(&key, &iv_v)
                .map_err(|_| "AES-128-CBC init failed")?
                .decrypt_padded_vec_mut::<Pkcs7>(&ct)
                .map_err(|_| "AES-128-CBC invalid PKCS#7 padding"),
            24 => Aes192CbcDec::new_from_slices(&key, &iv_v)
                .map_err(|_| "AES-192-CBC init failed")?
                .decrypt_padded_vec_mut::<Pkcs7>(&ct)
                .map_err(|_| "AES-192-CBC invalid PKCS#7 padding"),
            32 => Aes256CbcDec::new_from_slices(&key, &iv_v)
                .map_err(|_| "AES-256-CBC init failed")?
                .decrypt_padded_vec_mut::<Pkcs7>(&ct)
                .map_err(|_| "AES-256-CBC invalid PKCS#7 padding"),
            _ => Err("invalid key size"),
        });
        Ok(PyBytes::new(py, &out.map_err(crypto_err)?))
    }
}

/// AES-128 / AES-192 / AES-256 in CTR stream mode (`aes` + `ctr`).
#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct AesCtr {
    key: Vec<u8>,
}

#[pymethods]
impl AesCtr {
    #[new]
    pub fn new(key: &[u8]) -> PyResult<Self> {
        if !matches!(key.len(), 16 | 24 | 32) {
            return Err(crypto_err("AesCtr key must be 16, 24, or 32 bytes"));
        }
        Ok(Self { key: key.to_vec() })
    }

    #[staticmethod]
    #[pyo3(signature = (bits=256))]
    pub fn generate_key<'py>(py: Python<'py>, bits: usize) -> PyResult<Bound<'py, PyBytes>> {
        let len = match bits {
            128 => 16,
            192 => 24,
            256 => 32,
            _ => return Err(crypto_err("bits must be 128, 192, or 256")),
        };
        Ok(PyBytes::new(py, &fill_random(len)))
    }

    pub fn encrypt<'py>(&self, py: Python<'py>, data: &[u8], nonce: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        if nonce.len() != 16 {
            return Err(crypto_err("AES-CTR nonce/IV must be exactly 16 bytes"));
        }
        let (key, mut buf, n) = (self.key.clone(), data.to_vec(), nonce.to_vec());
        let res = py.detach(move || {
            match key.len() {
                16 => Aes128Ctr::new_from_slices(&key, &n)
                    .map_err(|_| "AES-128-CTR init failed")?
                    .apply_keystream(&mut buf),
                24 => Aes192Ctr::new_from_slices(&key, &n)
                    .map_err(|_| "AES-192-CTR init failed")?
                    .apply_keystream(&mut buf),
                32 => Aes256Ctr::new_from_slices(&key, &n)
                    .map_err(|_| "AES-256-CTR init failed")?
                    .apply_keystream(&mut buf),
                _ => return Err("invalid key size"),
            }
            Ok::<Vec<u8>, &str>(buf)
        });
        Ok(PyBytes::new(py, &res.map_err(crypto_err)?))
    }

    pub fn decrypt<'py>(&self, py: Python<'py>, data: &[u8], nonce: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        self.encrypt(py, data, nonce)
    }
}

/// Standard Fernet symmetric encryption — 100% wire-compatible with `cryptography.fernet.Fernet`.
#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct Fernet {
    hmac_template: HmacSha256,
    encryption_key: [u8; 16],
}

#[pymethods]
impl Fernet {
    #[new]
    pub fn new(key: &Bound<'_, PyAny>) -> PyResult<Self> {
        let decoded = with_bytes_like(key, |raw_b64| {
            B64_URL_PAD
                .decode(raw_b64)
                .or_else(|_| B64_URL.decode(trim_b64_pad(raw_b64)))
        })?
        .map_err(|_| crypto_err("Fernet key must be 32 url-safe base64-encoded bytes"))?;
        if decoded.len() != 32 {
            return Err(crypto_err("Fernet key must decode to exactly 32 bytes"));
        }
        let hmac_template = <HmacSha256 as Mac>::new_from_slice(&decoded[..16]).map_err(crypto_err)?;
        let mut encryption_key = [0u8; 16];
        encryption_key.copy_from_slice(&decoded[16..32]);
        Ok(Self { hmac_template, encryption_key })
    }

    #[staticmethod]
    pub fn generate_key() -> String {
        let mut raw = [0u8; 32];
        OsRng.fill_bytes(&mut raw);
        B64_URL_PAD.encode(raw)
    }

    pub fn encrypt(&self, py: Python<'_>, data: &Bound<'_, PyAny>) -> PyResult<String> {
        let ts = now_unix().to_be_bytes();
        let mut iv = [0u8; 16];
        OsRng.fill_bytes(&mut iv);
        let ek = self.encryption_key;
        let hmac_tpl = &self.hmac_template;
        with_bytes_like(data, |pt| {
            let run = || {
                let ct = Aes128CbcEnc::new_from_slices(&ek, &iv)
                    .map_err(|_| "Fernet AES init failed")?
                    .encrypt_padded_vec_mut::<Pkcs7>(pt);
                let mut body = Vec::with_capacity(1 + 8 + 16 + ct.len() + 32);
                body.push(0x80);
                body.extend_from_slice(&ts);
                body.extend_from_slice(&iv);
                body.extend_from_slice(&ct);
                let mut mac = hmac_tpl.clone();
                mac.update(&body);
                body.extend_from_slice(&mac.finalize().into_bytes());
                Ok::<String, &str>(B64_URL_PAD.encode(body))
            };
            if pt.len() >= GIL_RELEASE_AEAD { py.detach(run) } else { run() }
        })?
        .map_err(crypto_err)
    }

    #[pyo3(signature = (token, ttl=None))]
    pub fn decrypt<'py>(&self, py: Python<'py>, token: &Bound<'_, PyAny>, ttl: Option<u64>) -> PyResult<Bound<'py, PyBytes>> {
        let raw = with_bytes_like(token, |tok_bytes| {
            B64_URL_PAD
                .decode(tok_bytes)
                .or_else(|_| B64_URL.decode(trim_b64_pad(tok_bytes)))
        })?
        .map_err(|_| crypto_err("invalid Fernet token encoding"))?;
        if raw.len() < 1 + 8 + 16 + 16 + 32 || raw[0] != 0x80 {
            return Err(crypto_err("invalid Fernet token"));
        }
        let payload_end = raw.len() - 32;
        if (payload_end - 25) % 16 != 0 {
            return Err(crypto_err("invalid Fernet token length"));
        }
        let received_mac = &raw[payload_end..];
        let mut mac = self.hmac_template.clone();
        mac.update(&raw[..payload_end]);
        let expected_mac = mac.finalize().into_bytes();
        if !bool::from(expected_mac.as_slice().ct_eq(received_mac)) {
            return Err(crypto_err("Fernet token HMAC verification failed"));
        }
        let mut ts_arr = [0u8; 8];
        ts_arr.copy_from_slice(&raw[1..9]);
        let issued_at = u64::from_be_bytes(ts_arr);
        if let Some(max_age) = ttl {
            let now = now_unix();
            if now.saturating_sub(issued_at) > max_age || issued_at > now.saturating_add(MAX_CLOCK_SKEW) {
                return Err(crypto_err("Fernet token has expired or has invalid future timestamp"));
            }
        }
        let ek = self.encryption_key;
        let iv = &raw[9..25];
        let ct = &raw[25..payload_end];
        let run = || {
            Aes128CbcDec::new_from_slices(&ek, iv)
                .map_err(|_| "Fernet AES init failed")?
                .decrypt_padded_vec_mut::<Pkcs7>(ct)
                .map_err(|_| "Fernet invalid padding")
        };
        let out = if ct.len() >= GIL_RELEASE_AEAD { py.detach(run) } else { run() };
        Ok(PyBytes::new(py, &out.map_err(crypto_err)?))
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct ChaCha20Poly1305 {
    inner: RustChaCha,
}

#[pymethods]
impl ChaCha20Poly1305 {
    #[new]
    pub fn new(key: &[u8]) -> PyResult<Self> {
        let k: [u8; 32] = key.try_into().map_err(|_| crypto_err("ChaCha20Poly1305 key must be 32 bytes"))?;
        Ok(Self { inner: RustChaCha::new(&k.into()) })
    }
    #[staticmethod]
    pub fn generate_key<'py>(py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &fill_random(32))
    }
    #[pyo3(signature = (plaintext, nonce, aad=None))]
    pub fn encrypt<'py>(&self, py: Python<'py>, plaintext: &[u8], nonce: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        let nonce_arr: [u8; 12] = nonce.try_into().map_err(|_| crypto_err("nonce must be 12 bytes"))?;
        let ad = aad.unwrap_or(&[]);
        let inner = &self.inner;
        PyBytes::new_with(py, plaintext.len() + 16, |buf| {
            let (ct, tag_slot) = buf.split_at_mut(plaintext.len());
            ct.copy_from_slice(plaintext);
            let n = ChaChaNonce::from_slice(&nonce_arr);
            let tag = if plaintext.len() >= GIL_RELEASE_AEAD {
                py.detach(|| inner.encrypt_in_place_detached(n, ad, ct))
            } else {
                inner.encrypt_in_place_detached(n, ad, ct)
            }
            .map_err(|_| crypto_err("ChaCha20Poly1305 encrypt failed"))?;
            tag_slot.copy_from_slice(tag.as_slice());
            Ok(())
        })
    }
    #[pyo3(signature = (ciphertext, nonce, aad=None))]
    pub fn decrypt<'py>(&self, py: Python<'py>, ciphertext: &[u8], nonce: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        let nonce_arr: [u8; 12] = nonce.try_into().map_err(|_| crypto_err("nonce must be 12 bytes"))?;
        if ciphertext.len() < 16 { return Err(crypto_err("ChaCha20Poly1305 auth failed")); }
        let ad = aad.unwrap_or(&[]);
        let pt_len = ciphertext.len() - 16;
        let (ct_in, tag_in) = ciphertext.split_at(pt_len);
        let tag = ChaChaTag::from_slice(tag_in);
        let inner = &self.inner;
        PyBytes::new_with(py, pt_len, |buf| {
            buf.copy_from_slice(ct_in);
            let n = ChaChaNonce::from_slice(&nonce_arr);
            if pt_len >= GIL_RELEASE_AEAD {
                py.detach(|| inner.decrypt_in_place_detached(n, ad, buf, tag))
            } else {
                inner.decrypt_in_place_detached(n, ad, buf, tag)
            }
            .map_err(|_| crypto_err("ChaCha20Poly1305 auth failed"))?;
            Ok(())
        })
    }
    #[pyo3(signature = (plaintext, aad=None))]
    pub fn seal<'py>(&self, py: Python<'py>, plaintext: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        let ad = aad.unwrap_or(&[]);
        let inner = &self.inner;
        PyBytes::new_with(py, 12 + plaintext.len() + 16, |buf| {
            let (nonce_slot, rest) = buf.split_at_mut(12);
            OsRng.fill_bytes(nonce_slot);
            let (ct, tag_slot) = rest.split_at_mut(plaintext.len());
            ct.copy_from_slice(plaintext);
            let n = ChaChaNonce::from_slice(nonce_slot);
            let tag = if plaintext.len() >= GIL_RELEASE_AEAD {
                py.detach(|| inner.encrypt_in_place_detached(n, ad, ct))
            } else {
                inner.encrypt_in_place_detached(n, ad, ct)
            }
            .map_err(|_| crypto_err("seal failed"))?;
            tag_slot.copy_from_slice(tag.as_slice());
            Ok(())
        })
    }
    #[pyo3(signature = (sealed, aad=None))]
    pub fn open<'py>(&self, py: Python<'py>, sealed: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        if sealed.len() < 28 { return Err(crypto_err("sealed ciphertext too short")); }
        self.decrypt(py, &sealed[12..], &sealed[..12], aad)
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct XChaCha20Poly1305 {
    inner: RustXChaCha,
}

#[pymethods]
impl XChaCha20Poly1305 {
    #[new]
    pub fn new(key: &[u8]) -> PyResult<Self> {
        let k: [u8; 32] = key.try_into().map_err(|_| crypto_err("XChaCha20Poly1305 key must be 32 bytes"))?;
        Ok(Self { inner: RustXChaCha::new(&k.into()) })
    }
    #[staticmethod]
    pub fn generate_key<'py>(py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &fill_random(32))
    }
    #[pyo3(signature = (plaintext, nonce, aad=None))]
    pub fn encrypt<'py>(&self, py: Python<'py>, plaintext: &[u8], nonce: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        let nonce_arr: [u8; 24] = nonce.try_into().map_err(|_| crypto_err("nonce must be 24 bytes"))?;
        let ad = aad.unwrap_or(&[]);
        let inner = &self.inner;
        PyBytes::new_with(py, plaintext.len() + 16, |buf| {
            let (ct, tag_slot) = buf.split_at_mut(plaintext.len());
            ct.copy_from_slice(plaintext);
            let n = XNonce::from_slice(&nonce_arr);
            let tag = if plaintext.len() >= GIL_RELEASE_AEAD {
                py.detach(|| inner.encrypt_in_place_detached(n, ad, ct))
            } else {
                inner.encrypt_in_place_detached(n, ad, ct)
            }
            .map_err(|_| crypto_err("XChaCha20Poly1305 encrypt failed"))?;
            tag_slot.copy_from_slice(tag.as_slice());
            Ok(())
        })
    }
    #[pyo3(signature = (ciphertext, nonce, aad=None))]
    pub fn decrypt<'py>(&self, py: Python<'py>, ciphertext: &[u8], nonce: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        let nonce_arr: [u8; 24] = nonce.try_into().map_err(|_| crypto_err("nonce must be 24 bytes"))?;
        if ciphertext.len() < 16 { return Err(crypto_err("XChaCha20Poly1305 auth failed")); }
        let ad = aad.unwrap_or(&[]);
        let pt_len = ciphertext.len() - 16;
        let (ct_in, tag_in) = ciphertext.split_at(pt_len);
        let tag = ChaChaTag::from_slice(tag_in);
        let inner = &self.inner;
        PyBytes::new_with(py, pt_len, |buf| {
            buf.copy_from_slice(ct_in);
            let n = XNonce::from_slice(&nonce_arr);
            if pt_len >= GIL_RELEASE_AEAD {
                py.detach(|| inner.decrypt_in_place_detached(n, ad, buf, tag))
            } else {
                inner.decrypt_in_place_detached(n, ad, buf, tag)
            }
            .map_err(|_| crypto_err("XChaCha20Poly1305 auth failed"))?;
            Ok(())
        })
    }
    #[pyo3(signature = (plaintext, aad=None))]
    pub fn seal<'py>(&self, py: Python<'py>, plaintext: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        let ad = aad.unwrap_or(&[]);
        let inner = &self.inner;
        PyBytes::new_with(py, 24 + plaintext.len() + 16, |buf| {
            let (nonce_slot, rest) = buf.split_at_mut(24);
            OsRng.fill_bytes(nonce_slot);
            let (ct, tag_slot) = rest.split_at_mut(plaintext.len());
            ct.copy_from_slice(plaintext);
            let n = XNonce::from_slice(nonce_slot);
            let tag = if plaintext.len() >= GIL_RELEASE_AEAD {
                py.detach(|| inner.encrypt_in_place_detached(n, ad, ct))
            } else {
                inner.encrypt_in_place_detached(n, ad, ct)
            }
            .map_err(|_| crypto_err("seal failed"))?;
            tag_slot.copy_from_slice(tag.as_slice());
            Ok(())
        })
    }
    #[pyo3(signature = (sealed, aad=None))]
    pub fn open<'py>(&self, py: Python<'py>, sealed: &[u8], aad: Option<&[u8]>) -> PyResult<Bound<'py, PyBytes>> {
        if sealed.len() < 40 { return Err(crypto_err("sealed ciphertext too short")); }
        self.decrypt(py, &sealed[24..], &sealed[..24], aad)
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct SecretBox {
    inner: RustXChaCha,
}

#[pymethods]
impl SecretBox {
    #[new]
    pub fn new(key: &Bound<'_, PyAny>) -> PyResult<Self> {
        let raw = if let Ok(s) = key.extract::<String>() {
            B64_URL.decode(s.trim_end_matches('=')).or_else(|_| hex::decode(&s)).map_err(|_| crypto_err("invalid SecretBox key"))?
        } else {
            key.extract::<Vec<u8>>().map_err(|_| crypto_err("key must be bytes or str"))?
        };
        let k: [u8; 32] = raw.try_into().map_err(|_| crypto_err("SecretBox key must be 32 bytes"))?;
        Ok(Self { inner: RustXChaCha::new(&k.into()) })
    }
    #[staticmethod]
    pub fn generate_key() -> String {
        let mut raw = [0u8; 32];
        OsRng.fill_bytes(&mut raw);
        B64_URL.encode(raw)
    }
    pub fn encrypt(&self, py: Python<'_>, data: &Bound<'_, PyAny>) -> PyResult<String> {
        let ts = now_unix().to_be_bytes();
        let mut nonce = [0u8; 24];
        OsRng.fill_bytes(&mut nonce);
        let inner = &self.inner;
        with_bytes_like(data, |pt| {
            let run = || {
                let mut tok = vec![0u8; 33 + pt.len() + 16];
                tok[0] = 0x01;
                tok[1..9].copy_from_slice(&ts);
                tok[9..33].copy_from_slice(&nonce);
                tok[33..33 + pt.len()].copy_from_slice(pt);
                let (head_and_ct, tag_slot) = tok.split_at_mut(33 + pt.len());
                let (header, ct) = head_and_ct.split_at_mut(33);
                let tag = inner
                    .encrypt_in_place_detached(XNonce::from_slice(&nonce), &header[..9], ct)
                    .map_err(|_| "SecretBox encrypt failed")?;
                tag_slot.copy_from_slice(tag.as_slice());
                Ok::<String, &str>(B64_URL.encode(tok))
            };
            if pt.len() >= GIL_RELEASE_AEAD { py.detach(run) } else { run() }
        })?
        .map_err(crypto_err)
    }
    #[pyo3(signature = (token, ttl=None))]
    pub fn decrypt<'py>(&self, py: Python<'py>, token: &str, ttl: Option<u64>) -> PyResult<Bound<'py, PyBytes>> {
        let raw = B64_URL.decode(token.trim_end_matches('=')).map_err(|_| crypto_err("invalid base64url token"))?;
        if raw.len() < 49 || raw[0] != 0x01 { return Err(crypto_err("invalid SecretBox token")); }
        let pt_len = raw.len() - 33 - 16;
        let (body_in, tag_in) = raw[33..].split_at(pt_len);
        let tag = ChaChaTag::from_slice(tag_in);
        let inner = &self.inner;
        let pt_bytes = PyBytes::new_with(py, pt_len, |buf| {
            buf.copy_from_slice(body_in);
            let n = XNonce::from_slice(&raw[9..33]);
            let aad = &raw[..9];
            if pt_len >= GIL_RELEASE_AEAD {
                py.detach(|| inner.decrypt_in_place_detached(n, aad, buf, tag))
            } else {
                inner.decrypt_in_place_detached(n, aad, buf, tag)
            }
            .map_err(|_| crypto_err("SecretBox auth failed"))?;
            Ok(())
        })?;
        // Check TTL strictly AFTER AEAD authentication succeeds
        if let Some(max_age) = ttl {
            let mut ts_arr = [0u8; 8];
            ts_arr.copy_from_slice(&raw[1..9]);
            let issued_at = u64::from_be_bytes(ts_arr);
            let now = now_unix();
            if now.saturating_sub(issued_at) > max_age || issued_at > now.saturating_add(MAX_CLOCK_SKEW) {
                return Err(crypto_err("SecretBox token expired or has invalid future timestamp"));
            }
        }
        Ok(pt_bytes)
    }
}

// ─── 2. Asymmetric: RSA (OAEP, PSS, PKCS#1 v1.5, PEM/DER) ────────────────────

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct RsaPublicKey {
    inner: RustRsaPub,
}

#[pymethods]
impl RsaPublicKey {
    #[staticmethod]
    pub fn from_pem(pem: &str) -> PyResult<Self> {
        let inner = RustRsaPub::from_public_key_pem(pem)
            .ok()
            .or_else(|| RustRsaPub::from_pkcs1_pem(pem).ok())
            .ok_or_else(|| crypto_err("invalid RSA public key PEM"))?;
        if inner.size() * 8 < 2048 {
            return Err(crypto_err("RSA public key must be at least 2048 bits"));
        }
        Ok(Self { inner })
    }

    #[staticmethod]
    pub fn from_der(der: &[u8]) -> PyResult<Self> {
        let inner = RustRsaPub::from_public_key_der(der)
            .ok()
            .or_else(|| RustRsaPub::from_pkcs1_der(der).ok())
            .ok_or_else(|| crypto_err("invalid RSA public key DER"))?;
        if inner.size() * 8 < 2048 {
            return Err(crypto_err("RSA public key must be at least 2048 bits"));
        }
        Ok(Self { inner })
    }

    #[getter]
    pub fn bits(&self) -> usize {
        self.inner.size() * 8
    }

    pub fn to_pem(&self) -> PyResult<String> {
        self.inner.to_public_key_pem(LineEnding::LF).map_err(crypto_err)
    }

    pub fn to_der<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let doc = self.inner.to_public_key_der().map_err(crypto_err)?;
        Ok(PyBytes::new(py, doc.as_bytes()))
    }

    pub fn encrypt_oaep<'py>(&self, py: Python<'py>, plaintext: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        let pk = self.inner.clone();
        let pt = plaintext.to_vec();
        let out = py.detach(move || {
            let mut rng = OsRng;
            pk.encrypt(&mut rng, Oaep::new::<Sha256>(), &pt).map_err(|e| e.to_string())
        });
        Ok(PyBytes::new(py, &out.map_err(crypto_err)?))
    }

    pub fn verify_pss(&self, message: &[u8], signature: &[u8]) -> bool {
        let Ok(sig) = RsaPssSig::try_from(signature) else { return false; };
        let vk = RsaPssVerifyingKey::<Sha256>::new(self.inner.clone());
        vk.verify(message, &sig).is_ok()
    }

    pub fn verify_pkcs1v15(&self, message: &[u8], signature: &[u8]) -> bool {
        let Ok(sig) = RsaPkcs1Sig::try_from(signature) else { return false; };
        let vk = RsaPkcs1VerifyingKey::<Sha256>::new(self.inner.clone());
        vk.verify(message, &sig).is_ok()
    }

    pub fn __repr__(&self) -> String {
        format!("RsaPublicKey(bits={})", self.bits())
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct RsaPrivateKey {
    inner: RustRsaPriv,
}

#[pymethods]
impl RsaPrivateKey {
    #[staticmethod]
    #[pyo3(signature = (bits=2048))]
    pub fn generate(py: Python<'_>, bits: usize) -> PyResult<Self> {
        if !matches!(bits, 2048 | 3072 | 4096) {
            return Err(crypto_err("RSA key bits must be 2048, 3072, or 4096"));
        }
        let inner = py
            .detach(move || {
                let mut rng = OsRng;
                RustRsaPriv::new(&mut rng, bits).map_err(|e| e.to_string())
            })
            .map_err(crypto_err)?;
        Ok(Self { inner })
    }

    #[staticmethod]
    pub fn from_pem(pem: &str) -> PyResult<Self> {
        let inner = RustRsaPriv::from_pkcs8_pem(pem)
            .ok()
            .or_else(|| RustRsaPriv::from_pkcs1_pem(pem).ok())
            .ok_or_else(|| crypto_err("invalid RSA private key PEM"))?;
        if inner.size() * 8 < 2048 {
            return Err(crypto_err("RSA private key must be at least 2048 bits"));
        }
        Ok(Self { inner })
    }

    #[staticmethod]
    pub fn from_der(der: &[u8]) -> PyResult<Self> {
        let inner = RustRsaPriv::from_pkcs8_der(der)
            .ok()
            .or_else(|| RustRsaPriv::from_pkcs1_der(der).ok())
            .ok_or_else(|| crypto_err("invalid RSA private key DER"))?;
        if inner.size() * 8 < 2048 {
            return Err(crypto_err("RSA private key must be at least 2048 bits"));
        }
        Ok(Self { inner })
    }

    #[getter]
    pub fn bits(&self) -> usize {
        self.inner.size() * 8
    }

    pub fn public_key(&self) -> RsaPublicKey {
        RsaPublicKey { inner: RustRsaPub::from(&self.inner) }
    }

    pub fn to_pem(&self) -> PyResult<String> {
        self.inner.to_pkcs8_pem(LineEnding::LF).map(|z| z.to_string()).map_err(crypto_err)
    }

    pub fn to_der<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let doc = self.inner.to_pkcs8_der().map_err(crypto_err)?;
        Ok(PyBytes::new(py, doc.as_bytes()))
    }

    pub fn decrypt_oaep<'py>(&self, py: Python<'py>, ciphertext: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        let sk = &self.inner;
        let out = py.detach(|| sk.decrypt(Oaep::new::<Sha256>(), ciphertext).map_err(|e| e.to_string()));
        Ok(PyBytes::new(py, &out.map_err(crypto_err)?))
    }

    pub fn sign_pss<'py>(&self, py: Python<'py>, message: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        let sk = self.inner.clone();
        let msg = message.to_vec();
        let out = py.detach(move || {
            let mut rng = OsRng;
            let signer = RsaPssSigningKey::<Sha256>::new(sk);
            signer.sign_with_rng(&mut rng, &msg).to_bytes().to_vec()
        });
        Ok(PyBytes::new(py, &out))
    }

    pub fn sign_pkcs1v15<'py>(&self, py: Python<'py>, message: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
        let sk = self.inner.clone();
        let msg = message.to_vec();
        let out = py.detach(move || {
            let signer = RsaPkcs1SigningKey::<Sha256>::new(sk);
            signer.sign(&msg).to_bytes().to_vec()
        });
        Ok(PyBytes::new(py, &out))
    }

    pub fn __repr__(&self) -> String {
        format!("RsaPrivateKey(bits={})", self.bits())
    }
}

// ─── 3. Asymmetric: P-256 & secp256k1 (ECDSA + ECDH + PEM) ───────────────────

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct P256PublicKey {
    inner: P256Verify,
}

#[pymethods]
impl P256PublicKey {
    #[staticmethod]
    pub fn from_bytes(sec1: &[u8]) -> PyResult<Self> {
        let inner = P256Verify::from_sec1_bytes(sec1).map_err(crypto_err)?;
        Ok(Self { inner })
    }
    #[staticmethod]
    pub fn from_pem(pem: &str) -> PyResult<Self> {
        let pk = p256::PublicKey::from_public_key_pem(pem).map_err(crypto_err)?;
        Ok(Self { inner: P256Verify::from(pk) })
    }
    pub fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.inner.to_encoded_point(false).as_bytes())
    }
    pub fn to_pem(&self) -> PyResult<String> {
        let pk = p256::PublicKey::from(self.inner);
        pk.to_public_key_pem(LineEnding::LF).map_err(crypto_err)
    }
    pub fn verify(&self, message: &[u8], signature: &[u8]) -> bool {
        let sig = P256Sig::from_slice(signature).or_else(|_| P256Sig::from_der(signature));
        match sig {
            Ok(s) => self.inner.verify(message, &s).is_ok(),
            Err(_) => false,
        }
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct P256PrivateKey {
    inner: P256Sign,
}

#[pymethods]
impl P256PrivateKey {
    #[staticmethod]
    pub fn generate() -> Self {
        Self { inner: P256Sign::random(&mut OsRng) }
    }
    #[staticmethod]
    pub fn from_bytes(bytes: &[u8]) -> PyResult<Self> {
        let inner = P256Sign::from_slice(bytes).map_err(crypto_err)?;
        Ok(Self { inner })
    }
    #[staticmethod]
    pub fn from_pem(pem: &str) -> PyResult<Self> {
        let sk = p256::SecretKey::from_pkcs8_pem(pem).map_err(crypto_err)?;
        Ok(Self { inner: P256Sign::from(sk) })
    }
    pub fn public_key(&self) -> P256PublicKey {
        P256PublicKey { inner: *self.inner.verifying_key() }
    }
    pub fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.to_bytes())
    }
    pub fn to_pem(&self) -> PyResult<String> {
        let sk = p256::SecretKey::from_bytes(&self.inner.to_bytes()).map_err(crypto_err)?;
        sk.to_pkcs8_pem(LineEnding::LF).map(|z| z.to_string()).map_err(crypto_err)
    }
    pub fn sign<'py>(&self, py: Python<'py>, message: &[u8]) -> Bound<'py, PyBytes> {
        let sig: P256Sig = self.inner.sign(message);
        PyBytes::new(py, &sig.to_bytes())
    }
    pub fn sign_der<'py>(&self, py: Python<'py>, message: &[u8]) -> Bound<'py, PyBytes> {
        let sig: P256Sig = self.inner.sign(message);
        PyBytes::new(py, sig.to_der().as_bytes())
    }
    pub fn diffie_hellman<'py>(&self, py: Python<'py>, peer_public_key: &P256PublicKey) -> PyResult<Bound<'py, PyBytes>> {
        let sk = p256::SecretKey::from_bytes(&self.inner.to_bytes()).map_err(crypto_err)?;
        let peer_pk = p256::PublicKey::from(peer_public_key.inner);
        let shared = p256::ecdh::diffie_hellman(sk.to_nonzero_scalar(), peer_pk.as_affine());
        Ok(PyBytes::new(py, shared.raw_secret_bytes().as_slice()))
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct Secp256k1PublicKey {
    inner: K256Verify,
}

#[pymethods]
impl Secp256k1PublicKey {
    #[staticmethod]
    pub fn from_bytes(sec1: &[u8]) -> PyResult<Self> {
        let inner = K256Verify::from_sec1_bytes(sec1).map_err(crypto_err)?;
        Ok(Self { inner })
    }
    #[staticmethod]
    pub fn from_pem(pem: &str) -> PyResult<Self> {
        let pk = k256::PublicKey::from_public_key_pem(pem).map_err(crypto_err)?;
        Ok(Self { inner: K256Verify::from(pk) })
    }
    pub fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.inner.to_encoded_point(true).as_bytes())
    }
    pub fn to_pem(&self) -> PyResult<String> {
        let pk = k256::PublicKey::from(self.inner);
        pk.to_public_key_pem(LineEnding::LF).map_err(crypto_err)
    }
    pub fn verify(&self, message: &[u8], signature: &[u8]) -> bool {
        let sig = K256Sig::from_slice(signature).or_else(|_| K256Sig::from_der(signature));
        match sig {
            Ok(s) => self.inner.verify(message, &s).is_ok(),
            Err(_) => false,
        }
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct Secp256k1PrivateKey {
    inner: K256Sign,
}

#[pymethods]
impl Secp256k1PrivateKey {
    #[staticmethod]
    pub fn generate() -> Self {
        Self { inner: K256Sign::random(&mut OsRng) }
    }
    #[staticmethod]
    pub fn from_bytes(bytes: &[u8]) -> PyResult<Self> {
        let inner = K256Sign::from_slice(bytes).map_err(crypto_err)?;
        Ok(Self { inner })
    }
    #[staticmethod]
    pub fn from_pem(pem: &str) -> PyResult<Self> {
        let sk = k256::SecretKey::from_pkcs8_pem(pem).map_err(crypto_err)?;
        Ok(Self { inner: K256Sign::from(sk) })
    }
    pub fn public_key(&self) -> Secp256k1PublicKey {
        Secp256k1PublicKey { inner: *self.inner.verifying_key() }
    }
    pub fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.to_bytes())
    }
    pub fn to_pem(&self) -> PyResult<String> {
        let sk = k256::SecretKey::from_bytes(&self.inner.to_bytes()).map_err(crypto_err)?;
        sk.to_pkcs8_pem(LineEnding::LF).map(|z| z.to_string()).map_err(crypto_err)
    }
    pub fn sign<'py>(&self, py: Python<'py>, message: &[u8]) -> Bound<'py, PyBytes> {
        let sig: K256Sig = self.inner.sign(message);
        PyBytes::new(py, &sig.to_bytes())
    }
    pub fn diffie_hellman<'py>(&self, py: Python<'py>, peer_public_key: &Secp256k1PublicKey) -> PyResult<Bound<'py, PyBytes>> {
        let sk = k256::SecretKey::from_bytes(&self.inner.to_bytes()).map_err(crypto_err)?;
        let peer_pk = k256::PublicKey::from(peer_public_key.inner);
        let shared = k256::ecdh::diffie_hellman(sk.to_nonzero_scalar(), peer_pk.as_affine());
        Ok(PyBytes::new(py, shared.raw_secret_bytes().as_slice()))
    }
}

// ─── 4. Asymmetric: Ed25519 & X25519 ─────────────────────────────────────────

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct Ed25519PublicKey {
    inner: EdVerifyingKey,
}

#[pymethods]
impl Ed25519PublicKey {
    #[staticmethod]
    pub fn from_bytes(data: &[u8]) -> PyResult<Self> {
        let arr: [u8; 32] = data.try_into().map_err(|_| crypto_err("Ed25519 public key must be 32 bytes"))?;
        Ok(Self { inner: EdVerifyingKey::from_bytes(&arr).map_err(crypto_err)? })
    }
    #[staticmethod]
    pub fn from_hex(hex_str: &str) -> PyResult<Self> {
        Self::from_bytes(&hex::decode(hex_str).map_err(crypto_err)?)
    }
    pub fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> { PyBytes::new(py, self.inner.as_bytes()) }
    pub fn to_hex(&self) -> String { hex::encode(self.inner.as_bytes()) }
    pub fn verify(&self, message: &[u8], signature: &[u8]) -> bool {
        let Ok(arr): Result<[u8; 64], _> = signature.try_into() else { return false; };
        self.inner.verify_strict(message, &EdSig::from_bytes(&arr)).is_ok()
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct Ed25519PrivateKey {
    inner: EdSigningKey,
}

#[pymethods]
impl Ed25519PrivateKey {
    #[staticmethod]
    pub fn generate() -> Self {
        let mut seed = [0u8; 32];
        OsRng.fill_bytes(&mut seed);
        Self { inner: EdSigningKey::from_bytes(&seed) }
    }
    #[staticmethod]
    pub fn from_bytes(seed: &[u8]) -> PyResult<Self> {
        let arr: [u8; 32] = seed.try_into().map_err(|_| crypto_err("Ed25519 private key must be 32 bytes"))?;
        Ok(Self { inner: EdSigningKey::from_bytes(&arr) })
    }
    #[staticmethod]
    pub fn from_hex(hex_str: &str) -> PyResult<Self> {
        Self::from_bytes(&hex::decode(hex_str).map_err(crypto_err)?)
    }
    pub fn public_key(&self) -> Ed25519PublicKey { Ed25519PublicKey { inner: self.inner.verifying_key() } }
    pub fn sign<'py>(&self, py: Python<'py>, message: &[u8]) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.sign(message).to_bytes())
    }
    pub fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> { PyBytes::new(py, &self.inner.to_bytes()) }
    pub fn to_hex(&self) -> String { hex::encode(self.inner.to_bytes()) }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct X25519PublicKey {
    inner: RustX25519Pub,
}

#[pymethods]
impl X25519PublicKey {
    #[staticmethod]
    pub fn from_bytes(data: &[u8]) -> PyResult<Self> {
        let arr: [u8; 32] = data.try_into().map_err(|_| crypto_err("X25519 public key must be 32 bytes"))?;
        Ok(Self { inner: RustX25519Pub::from(arr) })
    }
    #[staticmethod]
    pub fn from_hex(hex_str: &str) -> PyResult<Self> { Self::from_bytes(&hex::decode(hex_str).map_err(crypto_err)?) }
    pub fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> { PyBytes::new(py, self.inner.as_bytes()) }
    pub fn to_hex(&self) -> String { hex::encode(self.inner.as_bytes()) }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct X25519PrivateKey {
    inner: StaticSecret,
}

#[pymethods]
impl X25519PrivateKey {
    #[staticmethod]
    pub fn generate() -> Self {
        let mut seed = [0u8; 32];
        OsRng.fill_bytes(&mut seed);
        Self { inner: StaticSecret::from(seed) }
    }
    #[staticmethod]
    pub fn from_bytes(data: &[u8]) -> PyResult<Self> {
        let arr: [u8; 32] = data.try_into().map_err(|_| crypto_err("X25519 private key must be 32 bytes"))?;
        Ok(Self { inner: StaticSecret::from(arr) })
    }
    #[staticmethod]
    pub fn from_hex(hex_str: &str) -> PyResult<Self> { Self::from_bytes(&hex::decode(hex_str).map_err(crypto_err)?) }
    pub fn public_key(&self) -> X25519PublicKey { X25519PublicKey { inner: RustX25519Pub::from(&self.inner) } }
    pub fn diffie_hellman<'py>(&self, py: Python<'py>, peer_public_key: &X25519PublicKey) -> PyResult<Bound<'py, PyBytes>> {
        let shared = self.inner.diffie_hellman(&peer_public_key.inner);
        if !shared.was_contributory() {
            return Err(crypto_err("X25519 shared secret is zero (invalid low-order peer public key)"));
        }
        Ok(PyBytes::new(py, shared.as_bytes()))
    }
    pub fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> { PyBytes::new(py, &self.inner.to_bytes()) }
    pub fn to_hex(&self) -> String { hex::encode(self.inner.to_bytes()) }
}

// ─── 5. X.509 Certificates (Pure-Rust Ed25519 Generator + x509-parser) ───────

fn der_tlv(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(6 + content.len());
    out.push(tag);
    let len = content.len();
    if len < 0x80 {
        out.push(len as u8);
    } else if len <= 0xFF {
        out.push(0x81);
        out.push(len as u8);
    } else if len <= 0xFFFF {
        out.push(0x82);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        let be = (len as u64).to_be_bytes();
        let start = be.iter().position(|&b| b != 0).unwrap_or(be.len() - 1);
        let len_bytes = &be[start..];
        out.push(0x80 | len_bytes.len() as u8);
        out.extend_from_slice(len_bytes);
    }
    out.extend_from_slice(content);
    out
}

fn der_seq(items: &[Vec<u8>]) -> Vec<u8> {
    let mut body = Vec::new();
    for item in items {
        body.extend_from_slice(item);
    }
    der_tlv(0x30, &body)
}

fn der_bit_string(bytes: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(1 + bytes.len());
    body.push(0x00);
    body.extend_from_slice(bytes);
    der_tlv(0x03, &body)
}

fn unix_to_asn1_time(secs: u64) -> Vec<u8> {
    // Civil date from Unix timestamp (Howard Hinnant algorithm)
    let z = (secs / 86400) as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    let rem = secs % 86400;
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    let ss = rem % 60;
    if year < 2050 {
        let s = format!("{:02}{:02}{:02}{:02}{:02}{:02}Z", year % 100, m, d, hh, mm, ss);
        der_tlv(0x17, s.as_bytes())
    } else {
        let s = format!("{:04}{:02}{:02}{:02}{:02}{:02}Z", year, m, d, hh, mm, ss);
        der_tlv(0x18, s.as_bytes())
    }
}

fn pem_wrap(label: &str, der: &[u8]) -> String {
    let b64 = B64_STD.encode(der);
    let mut out = format!("-----BEGIN {label}-----\n");
    for chunk in b64.as_bytes().chunks(64) {
        out.push_str(std::str::from_utf8(chunk).unwrap_or(""));
        out.push('\n');
    }
    out.push_str(&format!("-----END {label}-----\n"));
    out
}

/// Generate a Pure-Rust self-signed X.509 v3 Ed25519 certificate & PKCS#8 private key.
#[pyfunction]
#[pyo3(signature = (common_name="localhost", san_dns=None, valid_days=365))]
fn generate_self_signed_cert(
    py: Python<'_>,
    common_name: &str,
    san_dns: Option<Vec<String>>,
    valid_days: u64,
) -> PyResult<Py<PyAny>> {
    let mut seed = [0u8; 32];
    OsRng.fill_bytes(&mut seed);
    let sk = EdSigningKey::from_bytes(&seed);
    let pk_bytes = sk.verifying_key().to_bytes();

    // OID 1.3.101.112 (Ed25519): 06 03 2B 65 70
    let alg_ed25519 = der_seq(&[vec![0x06, 0x03, 0x2B, 0x65, 0x70]]);
    // Version v3: [0] EXPLICIT INTEGER 2
    let version = der_tlv(0xA0, &der_tlv(0x02, &[0x02]));
    // Positive random 16-byte serial number
    let mut serial_bytes = fill_random(16);
    serial_bytes[0] &= 0x7F;
    if serial_bytes[0] == 0 { serial_bytes[0] = 0x01; }
    let serial = der_tlv(0x02, &serial_bytes);

    // Subject / Issuer: SEQUENCE { SET { SEQUENCE { OID 2.5.4.3 (CN), UTF8String } } }
    let cn_attr = der_seq(&[
        vec![0x06, 0x03, 0x55, 0x04, 0x03],
        der_tlv(0x0C, common_name.as_bytes()),
    ]);
    let name = der_seq(&[der_tlv(0x31, &cn_attr)]);

    let now = now_unix();
    let not_before = unix_to_asn1_time(now);
    let not_after = unix_to_asn1_time(now.saturating_add(valid_days.saturating_mul(86400)));
    let validity = der_seq(&[not_before, not_after]);

    let spki = der_seq(&[alg_ed25519.clone(), der_bit_string(&pk_bytes)]);

    let mut tbs_items = vec![version, serial, alg_ed25519.clone(), name.clone(), validity, name, spki];

    // Optional SAN extension (OID 2.5.29.17 = 55 1D 11)
    let dns_list = san_dns.unwrap_or_else(|| vec![common_name.to_string()]);
    if !dns_list.is_empty() {
        let mut san_entries = Vec::new();
        for dns in &dns_list {
            san_entries.push(der_tlv(0x82, dns.as_bytes()));
        }
        let san_val = der_tlv(0x04, &der_seq(&san_entries));
        let san_ext = der_seq(&[vec![0x06, 0x03, 0x55, 0x1D, 0x11], san_val]);
        tbs_items.push(der_tlv(0xA3, &der_seq(&[san_ext])));
    }

    let tbs_der = der_seq(&tbs_items);
    let sig = sk.sign(&tbs_der).to_bytes();
    let cert_der = der_seq(&[tbs_der, alg_ed25519.clone(), der_bit_string(&sig)]);

    // PKCS#8 PrivateKeyInfo for Ed25519
    let pkcs8_key_der = der_seq(&[
        der_tlv(0x02, &[0x00]),
        alg_ed25519,
        der_tlv(0x04, &der_tlv(0x04, &seed)),
    ]);

    let d = PyDict::new(py);
    d.set_item("cert_pem", pem_wrap("CERTIFICATE", &cert_der))?;
    d.set_item("key_pem", pem_wrap("PRIVATE KEY", &pkcs8_key_der))?;
    d.set_item("cert_der", PyBytes::new(py, &cert_der))?;
    d.set_item("key_der", PyBytes::new(py, &pkcs8_key_der))?;
    d.set_item("sha256_fingerprint", hex::encode(Sha256::digest(&cert_der)))?;
    Ok(d.into_any().unbind())
}

/// Parse any PEM or DER X.509 certificate and return its metadata (`x509-parser`).
#[pyfunction]
fn parse_x509_cert(py: Python<'_>, cert_pem_or_der: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let raw = extract_bytes_like(cert_pem_or_der)?;
    let der_owned: Vec<u8> = if raw.starts_with(b"-----BEGIN") {
        let (_, pem) = x509_parser::pem::parse_x509_pem(&raw)
            .map_err(|e| crypto_err(format!("invalid X.509 PEM: {e}")))?;
        pem.contents
    } else {
        raw
    };

    let (_, cert) = x509_parser::parse_x509_certificate(&der_owned)
        .map_err(|e| crypto_err(format!("invalid X.509 DER: {e}")))?;

    let d = PyDict::new(py);
    d.set_item("version", cert.version().0 + 1)?;
    d.set_item("subject", cert.subject().to_string())?;
    d.set_item("issuer", cert.issuer().to_string())?;
    d.set_item("serial_hex", cert.raw_serial_as_string())?;
    d.set_item("not_before", cert.validity().not_before.to_rfc2822().unwrap_or_default())?;
    d.set_item("not_after", cert.validity().not_after.to_rfc2822().unwrap_or_default())?;
    d.set_item("is_ca", cert.is_ca())?;
    d.set_item("sha256_fingerprint", hex::encode(Sha256::digest(&der_owned)))?;

    let san_list = PyList::empty(py);
    if let Ok(Some(san_ext)) = cert.subject_alternative_name() {
        for name in &san_ext.value.general_names {
            if let x509_parser::extensions::GeneralName::DNSName(dns) = name {
                san_list.append(*dns)?;
            }
        }
    }
    d.set_item("san_dns", san_list)?;
    Ok(d.into_any().unbind())
}

// ─── 6. Streaming Hasher (Chunked multi-GB hashing) ──────────────────────────

#[derive(Clone)]
enum HasherState {
    Sha256(Sha256),
    Sha384(Sha384),
    Sha512(Sha512),
    Sha3_256(Sha3_256),
    Sha3_512(Sha3_512),
    Blake2b(Blake2b512),
    Blake2s(Blake2s256),
    Blake3(::blake3::Hasher),
    Sha1(Sha1),
    Md5(Md5),
}

/// Streaming incremental cryptographic hasher (`.update(chunk)` -> `.digest()` / `.hexdigest()`).
#[pyclass]
pub struct Hasher {
    algo: String,
    state: HasherState,
}

#[pymethods]
impl Hasher {
    #[new]
    #[pyo3(signature = (algorithm="sha256"))]
    pub fn new(algorithm: &str) -> PyResult<Self> {
        let algo = algorithm.to_ascii_lowercase().replace('-', "_");
        let state = match algo.as_str() {
            "sha256" => HasherState::Sha256(Sha256::new()),
            "sha384" => HasherState::Sha384(Sha384::new()),
            "sha512" => HasherState::Sha512(Sha512::new()),
            "sha3_256" => HasherState::Sha3_256(Sha3_256::new()),
            "sha3_512" => HasherState::Sha3_512(Sha3_512::new()),
            "blake2b" => HasherState::Blake2b(Blake2b512::new()),
            "blake2s" => HasherState::Blake2s(Blake2s256::new()),
            "blake3" => HasherState::Blake3(::blake3::Hasher::new()),
            "sha1" => HasherState::Sha1(Sha1::new()),
            "md5" => HasherState::Md5(Md5::new()),
            _ => return Err(crypto_err(format!("unsupported streaming hash algorithm: {algorithm}"))),
        };
        Ok(Self { algo, state })
    }

    pub fn update(&mut self, py: Python<'_>, data: &Bound<'_, PyAny>) -> PyResult<()> {
        let bytes = extract_bytes_like(data)?;
        let st = &mut self.state;
        py.detach(move || match st {
            HasherState::Sha256(h) => h.update(&bytes),
            HasherState::Sha384(h) => h.update(&bytes),
            HasherState::Sha512(h) => h.update(&bytes),
            HasherState::Sha3_256(h) => h.update(&bytes),
            HasherState::Sha3_512(h) => h.update(&bytes),
            HasherState::Blake2b(h) => h.update(&bytes),
            HasherState::Blake2s(h) => h.update(&bytes),
            HasherState::Blake3(h) => { h.update(&bytes); }
            HasherState::Sha1(h) => h.update(&bytes),
            HasherState::Md5(h) => h.update(&bytes),
        });
        Ok(())
    }

    pub fn digest<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        let bytes: Vec<u8> = match &self.state {
            HasherState::Sha256(h) => h.clone().finalize().to_vec(),
            HasherState::Sha384(h) => h.clone().finalize().to_vec(),
            HasherState::Sha512(h) => h.clone().finalize().to_vec(),
            HasherState::Sha3_256(h) => h.clone().finalize().to_vec(),
            HasherState::Sha3_512(h) => h.clone().finalize().to_vec(),
            HasherState::Blake2b(h) => h.clone().finalize().to_vec(),
            HasherState::Blake2s(h) => h.clone().finalize().to_vec(),
            HasherState::Blake3(h) => h.finalize().as_bytes().to_vec(),
            HasherState::Sha1(h) => h.clone().finalize().to_vec(),
            HasherState::Md5(h) => h.clone().finalize().to_vec(),
        };
        PyBytes::new(py, &bytes)
    }

    pub fn hexdigest(&self) -> String {
        let bytes: Vec<u8> = match &self.state {
            HasherState::Sha256(h) => h.clone().finalize().to_vec(),
            HasherState::Sha384(h) => h.clone().finalize().to_vec(),
            HasherState::Sha512(h) => h.clone().finalize().to_vec(),
            HasherState::Sha3_256(h) => h.clone().finalize().to_vec(),
            HasherState::Sha3_512(h) => h.clone().finalize().to_vec(),
            HasherState::Blake2b(h) => h.clone().finalize().to_vec(),
            HasherState::Blake2s(h) => h.clone().finalize().to_vec(),
            HasherState::Blake3(h) => h.finalize().as_bytes().to_vec(),
            HasherState::Sha1(h) => h.clone().finalize().to_vec(),
            HasherState::Md5(h) => h.clone().finalize().to_vec(),
        };
        hex::encode(bytes)
    }

    pub fn copy(&self) -> Self {
        Self { algo: self.algo.clone(), state: self.state.clone() }
    }

    #[getter]
    pub fn name(&self) -> &str {
        &self.algo
    }
}

// ─── 7. Password Hashing & KDFs (Argon2id, bcrypt, scrypt, PBKDF2, HKDF) ────

#[pyfunction]
fn argon2_hash(py: Python<'_>, password: &Bound<'_, PyAny>) -> PyResult<String> {
    let pw = extract_bytes_like(password)?;
    py.detach(move || {
        let salt = SaltString::generate(&mut ArgonOsRng);
        Argon2::default().hash_password(&pw, &salt).map(|h| h.to_string()).map_err(|e| e.to_string())
    })
    .map_err(crypto_err)
}

#[pyfunction]
fn argon2_verify(py: Python<'_>, password: &Bound<'_, PyAny>, phc_hash: &str) -> PyResult<bool> {
    let pw = extract_bytes_like(password)?;
    let hash_str = phc_hash.to_string();
    Ok(py.detach(move || {
        let Ok(parsed) = PasswordHash::new(&hash_str) else { return false; };
        if let Ok(params) = argon2::Params::try_from(&parsed) {
            if params.m_cost() > 262_144 || params.t_cost() > 10 || params.p_cost() > 16 {
                return false;
            }
        }
        Argon2::default().verify_password(&pw, &parsed).is_ok()
    }))
}

#[pyfunction]
#[pyo3(signature = (password, cost=12))]
fn bcrypt_hash(py: Python<'_>, password: &Bound<'_, PyAny>, cost: u32) -> PyResult<String> {
    let pw = extract_bytes_like(password)?;
    py.detach(move || ::bcrypt::hash(&pw, cost).map_err(|e| e.to_string())).map_err(crypto_err)
}

#[pyfunction]
fn bcrypt_verify(py: Python<'_>, password: &Bound<'_, PyAny>, hash_str: &str) -> PyResult<bool> {
    if !hash_str.is_ascii() { return Ok(false); }
    let pw = extract_bytes_like(password)?;
    let hs = hash_str.to_string();
    Ok(py.detach(move || ::bcrypt::verify(&pw, &hs).unwrap_or(false)))
}

#[pyfunction]
#[pyo3(signature = (password, salt, log_n=15, r=8, p=1, dklen=32))]
fn scrypt_kdf<'py>(
    py: Python<'py>,
    password: &Bound<'_, PyAny>,
    salt: &[u8],
    log_n: u8,
    r: u32,
    p: u32,
    dklen: usize,
) -> PyResult<Bound<'py, PyBytes>> {
    if log_n > 20 || r == 0 || r > 32 || p == 0 || p > 16 || dklen == 0 || dklen > 4096 {
        return Err(crypto_err("scrypt parameters out of safe bounds (log_n<=20, r<=32, p<=16, 1<=dklen<=4096)"));
    }
    let pw = extract_bytes_like(password)?;
    let salt_v = salt.to_vec();
    let out = py
        .detach(move || {
            let params = ::scrypt::Params::new(log_n, r, p, dklen).map_err(|e| e.to_string())?;
            let mut buf = vec![0u8; dklen];
            ::scrypt::scrypt(&pw, &salt_v, &params, &mut buf).map_err(|e| e.to_string())?;
            Ok::<Vec<u8>, String>(buf)
        })
        .map_err(crypto_err)?;
    Ok(PyBytes::new(py, &out))
}

#[pyfunction]
#[pyo3(signature = (password, salt, iterations=600_000, dklen=32))]
fn pbkdf2_sha256<'py>(py: Python<'py>, password: &Bound<'_, PyAny>, salt: &[u8], iterations: u32, dklen: usize) -> PyResult<Bound<'py, PyBytes>> {
    if iterations == 0 || iterations > 10_000_000 || dklen == 0 || dklen > 4096 { return Err(crypto_err("PBKDF2 parameters out of safe bounds")); }
    let (pw, salt_v) = (extract_bytes_like(password)?, salt.to_vec());
    let out = py.detach(move || { let mut b = vec![0u8; dklen]; pbkdf2::pbkdf2_hmac::<Sha256>(&pw, &salt_v, iterations, &mut b); b });
    Ok(PyBytes::new(py, &out))
}

#[pyfunction]
#[pyo3(signature = (password, salt, iterations=600_000, dklen=32))]
fn pbkdf2_sha512<'py>(py: Python<'py>, password: &Bound<'_, PyAny>, salt: &[u8], iterations: u32, dklen: usize) -> PyResult<Bound<'py, PyBytes>> {
    if iterations == 0 || iterations > 10_000_000 || dklen == 0 || dklen > 4096 { return Err(crypto_err("PBKDF2 parameters out of safe bounds")); }
    let (pw, salt_v) = (extract_bytes_like(password)?, salt.to_vec());
    let out = py.detach(move || { let mut b = vec![0u8; dklen]; pbkdf2::pbkdf2_hmac::<Sha512>(&pw, &salt_v, iterations, &mut b); b });
    Ok(PyBytes::new(py, &out))
}

#[pyfunction]
#[pyo3(signature = (ikm, salt=None, info=None, length=32))]
fn hkdf_sha256<'py>(py: Python<'py>, ikm: &[u8], salt: Option<&[u8]>, info: Option<&[u8]>, length: usize) -> PyResult<Bound<'py, PyBytes>> {
    if length == 0 || length > 255 * 32 {
        return Err(crypto_err("HKDF-SHA256 length must be between 1 and 8160 bytes"));
    }
    let salt = salt.unwrap_or(&[]);
    let info = info.unwrap_or(&[]);
    let hk = Hkdf::<Sha256>::new(if salt.is_empty() { None } else { Some(salt) }, ikm);
    PyBytes::new_with(py, length, |buf| {
        hk.expand(info, buf).map_err(|_| crypto_err("HKDF-SHA256 invalid length"))
    })
}

#[pyfunction]
#[pyo3(signature = (ikm, salt=None, info=None, length=32))]
fn hkdf_sha512<'py>(py: Python<'py>, ikm: &[u8], salt: Option<&[u8]>, info: Option<&[u8]>, length: usize) -> PyResult<Bound<'py, PyBytes>> {
    if length == 0 || length > 255 * 64 {
        return Err(crypto_err("HKDF-SHA512 length must be between 1 and 16320 bytes"));
    }
    let salt = salt.unwrap_or(&[]);
    let info = info.unwrap_or(&[]);
    let hk = Hkdf::<Sha512>::new(if salt.is_empty() { None } else { Some(salt) }, ikm);
    PyBytes::new_with(py, length, |buf| {
        hk.expand(info, buf).map_err(|_| crypto_err("HKDF-SHA512 invalid length"))
    })
}

// ─── 8. One-Shot Digests & HMAC ──────────────────────────────────────────────

fn hash_oneshot<'py, const N: usize, F>(py: Python<'py>, data: &Bound<'_, PyAny>, f: F) -> PyResult<Bound<'py, PyBytes>>
where
    F: FnOnce(&[u8]) -> [u8; N] + Send,
{
    with_bytes_like(data, |slice| {
        let digest = if slice.len() >= GIL_RELEASE_HASH { py.detach(|| f(slice)) } else { f(slice) };
        PyBytes::new(py, &digest)
    })
}

#[pyfunction] fn sha256<'py>(py: Python<'py>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> { hash_oneshot(py, data, |b| Sha256::digest(b).into()) }
#[pyfunction] fn sha384<'py>(py: Python<'py>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> { hash_oneshot(py, data, |b| Sha384::digest(b).into()) }
#[pyfunction] fn sha512<'py>(py: Python<'py>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> { hash_oneshot(py, data, |b| Sha512::digest(b).into()) }
#[pyfunction] fn sha3_256<'py>(py: Python<'py>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> { hash_oneshot(py, data, |b| Sha3_256::digest(b).into()) }
#[pyfunction] fn sha3_512<'py>(py: Python<'py>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> { hash_oneshot(py, data, |b| Sha3_512::digest(b).into()) }
#[pyfunction] fn blake2b<'py>(py: Python<'py>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> { hash_oneshot(py, data, |b| Blake2b512::digest(b).into()) }
#[pyfunction] fn blake2s<'py>(py: Python<'py>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> { hash_oneshot(py, data, |b| Blake2s256::digest(b).into()) }
#[pyfunction(name = "sha1")] fn py_sha1<'py>(py: Python<'py>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> { hash_oneshot(py, data, |b| Sha1::digest(b).into()) }
#[pyfunction(name = "md5")] fn py_md5<'py>(py: Python<'py>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> { hash_oneshot(py, data, |b| Md5::digest(b).into()) }
#[pyfunction(name = "blake3")] fn py_blake3<'py>(py: Python<'py>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> { hash_oneshot(py, data, |b| *::blake3::hash(b).as_bytes()) }

#[pyfunction]
fn blake3_keyed<'py>(py: Python<'py>, key: &[u8], data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> {
    let k: [u8; 32] = key.try_into().map_err(|_| crypto_err("blake3_keyed key must be 32 bytes"))?;
    let b = extract_bytes_like(data)?;
    Ok(PyBytes::new(py, &py.detach(move || ::blake3::keyed_hash(&k, &b).as_bytes().to_vec())))
}

#[pyfunction]
fn blake3_derive_key<'py>(py: Python<'py>, context: &str, key_material: &[u8]) -> Bound<'py, PyBytes> {
    let (ctx, km) = (context.to_string(), key_material.to_vec());
    PyBytes::new(py, &py.detach(move || ::blake3::derive_key(&ctx, &km).to_vec()))
}

#[pyfunction]
fn hexdigest(py: Python<'_>, algorithm: &str, data: &Bound<'_, PyAny>) -> PyResult<String> {
    let mut h = Hasher::new(algorithm)?;
    h.update(py, data)?;
    Ok(h.hexdigest())
}

#[pyfunction]
fn hmac_sha256<'py>(py: Python<'py>, key: &Bound<'_, PyAny>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> {
    let (k, d) = (extract_bytes_like(key)?, extract_bytes_like(data)?);
    let mut mac = <HmacSha256 as Mac>::new_from_slice(&k).map_err(crypto_err)?;
    mac.update(&d);
    Ok(PyBytes::new(py, &mac.finalize().into_bytes()))
}

#[pyfunction]
fn hmac_sha512<'py>(py: Python<'py>, key: &Bound<'_, PyAny>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> {
    let (k, d) = (extract_bytes_like(key)?, extract_bytes_like(data)?);
    let mut mac = <HmacSha512 as Mac>::new_from_slice(&k).map_err(crypto_err)?;
    mac.update(&d);
    Ok(PyBytes::new(py, &mac.finalize().into_bytes()))
}

#[pyfunction]
fn hmac_sha1<'py>(py: Python<'py>, key: &Bound<'_, PyAny>, data: &Bound<'_, PyAny>) -> PyResult<Bound<'py, PyBytes>> {
    let (k, d) = (extract_bytes_like(key)?, extract_bytes_like(data)?);
    let mut mac = <HmacSha1 as Mac>::new_from_slice(&k).map_err(crypto_err)?;
    mac.update(&d);
    Ok(PyBytes::new(py, &mac.finalize().into_bytes()))
}

#[pyfunction]
#[pyo3(signature = (key, data, signature, algo="sha256"))]
fn hmac_verify(key: &Bound<'_, PyAny>, data: &Bound<'_, PyAny>, signature: &Bound<'_, PyAny>, algo: &str) -> PyResult<bool> {
    let (k, d) = (extract_bytes_like(key)?, extract_bytes_like(data)?);
    let sig_bytes = if let Ok(s) = signature.extract::<String>() {
        hex::decode(&s).map_err(|_| crypto_err("invalid hex signature"))?
    } else {
        signature.extract::<Vec<u8>>().map_err(|_| crypto_err("signature must be bytes or hex str"))?
    };
    let expected: Vec<u8> = match algo.to_ascii_lowercase().as_str() {
        "sha256" | "sha-256" => { let mut m = <HmacSha256 as Mac>::new_from_slice(&k).map_err(crypto_err)?; m.update(&d); m.finalize().into_bytes().to_vec() }
        "sha512" | "sha-512" => { let mut m = <HmacSha512 as Mac>::new_from_slice(&k).map_err(crypto_err)?; m.update(&d); m.finalize().into_bytes().to_vec() }
        "sha1" | "sha-1" => { let mut m = <HmacSha1 as Mac>::new_from_slice(&k).map_err(crypto_err)?; m.update(&d); m.finalize().into_bytes().to_vec() }
        other => return Err(crypto_err(format!("unsupported HMAC algorithm: {other}"))),
    };
    Ok(expected.len() == sig_bytes.len() && bool::from(expected.as_slice().ct_eq(sig_bytes.as_slice())))
}

#[pyfunction]
fn constant_time_eq(a: &Bound<'_, PyAny>, b: &Bound<'_, PyAny>) -> PyResult<bool> {
    let (ab, bb) = (extract_bytes_like(a)?, extract_bytes_like(b)?);
    Ok(ab.len() == bb.len() && bool::from(ab.as_slice().ct_eq(bb.as_slice())))
}

// ─── 9. JWT (HS256 / HS512 / EdDSA / RS256 / ES256) ──────────────────────────

#[pyfunction]
#[pyo3(signature = (payload, key, alg="HS256", exp_seconds=None))]
fn jwt_encode(
    payload: &Bound<'_, PyDict>,
    key: &Bound<'_, PyAny>,
    alg: &str,
    exp_seconds: Option<u64>,
) -> PyResult<String> {
    let mut claims = match py_to_json(payload.as_any())? {
        serde_json::Value::Object(m) => m,
        _ => return Err(crypto_err("JWT payload must be a dict")),
    };
    if let Some(secs) = exp_seconds {
        let now = now_unix();
        claims.entry("iat".to_string()).or_insert_with(|| serde_json::Value::Number(now.into()));
        claims.insert("exp".to_string(), serde_json::Value::Number(now.saturating_add(secs).into()));
    }

    let alg_norm = match alg {
        "HS256" | "HS512" | "EdDSA" | "RS256" | "ES256" => alg,
        _ => return Err(crypto_err(format!("unsupported JWT alg '{alg}' (use HS256, HS512, EdDSA, RS256, or ES256)"))),
    };

    let header_json = format!(r#"{{"alg":"{alg_norm}","typ":"JWT"}}"#);
    let payload_json = serde_json::to_string(&serde_json::Value::Object(claims)).map_err(crypto_err)?;
    let signing_input = format!(
        "{}.{}",
        B64_URL.encode(header_json.as_bytes()),
        B64_URL.encode(payload_json.as_bytes())
    );

    let sig: Vec<u8> = match alg_norm {
        "HS256" => {
            let k = extract_bytes_like(key)?;
            let mut mac = <HmacSha256 as Mac>::new_from_slice(&k).map_err(crypto_err)?;
            mac.update(signing_input.as_bytes());
            mac.finalize().into_bytes().to_vec()
        }
        "HS512" => {
            let k = extract_bytes_like(key)?;
            let mut mac = <HmacSha512 as Mac>::new_from_slice(&k).map_err(crypto_err)?;
            mac.update(signing_input.as_bytes());
            mac.finalize().into_bytes().to_vec()
        }
        "EdDSA" => {
            let priv_key = key.extract::<PyRef<'_, Ed25519PrivateKey>>()
                .map_err(|_| crypto_err("EdDSA jwt_encode requires Ed25519PrivateKey"))?;
            priv_key.inner.sign(signing_input.as_bytes()).to_bytes().to_vec()
        }
        "RS256" => {
            let priv_key = key.extract::<PyRef<'_, RsaPrivateKey>>()
                .map_err(|_| crypto_err("RS256 jwt_encode requires RsaPrivateKey"))?;
            let signer = RsaPkcs1SigningKey::<Sha256>::new(priv_key.inner.clone());
            signer.sign(signing_input.as_bytes()).to_bytes().to_vec()
        }
        "ES256" => {
            let priv_key = key.extract::<PyRef<'_, P256PrivateKey>>()
                .map_err(|_| crypto_err("ES256 jwt_encode requires P256PrivateKey"))?;
            let s: P256Sig = priv_key.inner.sign(signing_input.as_bytes());
            let s = s.normalize_s().unwrap_or(s);
            s.to_bytes().to_vec()
        }
        _ => unreachable!(),
    };

    Ok(format!("{signing_input}.{}", B64_URL.encode(sig)))
}

#[pyfunction]
#[pyo3(signature = (token, key, alg="HS256", verify_exp=true))]
fn jwt_decode(
    py: Python<'_>,
    token: &str,
    key: &Bound<'_, PyAny>,
    alg: &str,
    verify_exp: bool,
) -> PyResult<Py<PyAny>> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(crypto_err("invalid JWT format"));
    }
    let header_bytes = B64_URL.decode(parts[0]).map_err(|_| crypto_err("invalid JWT header encoding"))?;
    let header: serde_json::Value = serde_json::from_slice(&header_bytes).map_err(|_| crypto_err("invalid JWT header JSON"))?;
    let token_alg = header.get("alg").and_then(|v| v.as_str()).ok_or_else(|| crypto_err("missing alg"))?;
    if token_alg != alg {
        return Err(crypto_err(format!("JWT alg mismatch: expected {alg}, got {token_alg}")));
    }

    let sig = B64_URL.decode(parts[2]).map_err(|_| crypto_err("invalid JWT signature encoding"))?;
    let signing_input = format!("{}.{}", parts[0], parts[1]);

    let valid = match alg {
        "HS256" => {
            let k = extract_bytes_like(key)?;
            let mut mac = <HmacSha256 as Mac>::new_from_slice(&k).map_err(crypto_err)?;
            mac.update(signing_input.as_bytes());
            let expected = mac.finalize().into_bytes();
            expected.len() == sig.len() && bool::from(expected.as_slice().ct_eq(sig.as_slice()))
        }
        "HS512" => {
            let k = extract_bytes_like(key)?;
            let mut mac = <HmacSha512 as Mac>::new_from_slice(&k).map_err(crypto_err)?;
            mac.update(signing_input.as_bytes());
            let expected = mac.finalize().into_bytes();
            expected.len() == sig.len() && bool::from(expected.as_slice().ct_eq(sig.as_slice()))
        }
        "EdDSA" => {
            let pub_key = key.extract::<PyRef<'_, Ed25519PublicKey>>()
                .map_err(|_| crypto_err("EdDSA jwt_decode requires Ed25519PublicKey"))?;
            pub_key.verify(signing_input.as_bytes(), &sig)
        }
        "RS256" => {
            let pub_key = key.extract::<PyRef<'_, RsaPublicKey>>()
                .map_err(|_| crypto_err("RS256 jwt_decode requires RsaPublicKey"))?;
            pub_key.verify_pkcs1v15(signing_input.as_bytes(), &sig)
        }
        "ES256" => {
            let pub_key = key.extract::<PyRef<'_, P256PublicKey>>()
                .map_err(|_| crypto_err("ES256 jwt_decode requires P256PublicKey"))?;
            if sig.len() != 64 {
                false
            } else if let Ok(s) = P256Sig::from_slice(&sig) {
                s.normalize_s().is_none() && pub_key.inner.verify(signing_input.as_bytes(), &s).is_ok()
            } else {
                false
            }
        }
        _ => return Err(crypto_err(format!("unsupported JWT alg '{alg}'"))),
    };

    if !valid {
        return Err(crypto_err("JWT signature verification failed"));
    }

    let payload_bytes = B64_URL.decode(parts[1]).map_err(|_| crypto_err("invalid JWT payload encoding"))?;
    let claims: serde_json::Value = serde_json::from_slice(&payload_bytes).map_err(|_| crypto_err("invalid JWT payload JSON"))?;

    if verify_exp {
        let now = now_unix() as i128;
        if let Some(v) = claims.get("exp") {
            let exp = v.as_i64().map(i128::from)
                .or_else(|| v.as_u64().map(i128::from))
                .or_else(|| v.as_f64().filter(|f| f.is_finite()).map(|f| f as i128))
                .ok_or_else(|| crypto_err("invalid JWT exp claim"))?;
            if now >= exp { return Err(crypto_err("JWT token has expired")); }
        }
        if let Some(v) = claims.get("nbf") {
            let nbf = v.as_i64().map(i128::from)
                .or_else(|| v.as_u64().map(i128::from))
                .or_else(|| v.as_f64().filter(|f| f.is_finite()).map(|f| f as i128))
                .ok_or_else(|| crypto_err("invalid JWT nbf claim"))?;
            if now < nbf { return Err(crypto_err("JWT token is not yet valid (nbf)")); }
        }
    }

    json_to_py(py, &claims)
}

// ─── 10. Telegram Mini App & Login Widget Verification ───────────────────────

#[pyfunction]
#[pyo3(signature = (init_data, bot_token, max_age=86400))]
fn verify_webapp_init_data(py: Python<'_>, init_data: &str, bot_token: &str, max_age: Option<u64>) -> PyResult<Py<PyAny>> {
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    let mut received_hash: Option<String> = None;

    for pair in init_data.split('&') {
        if pair.is_empty() { continue; }
        if let Some((rk, rv)) = pair.split_once('=') {
            let (k, v) = (percent_decode(rk), percent_decode(rv));
            if k == "hash" {
                if received_hash.replace(v).is_some() {
                    return Err(crypto_err("duplicate hash in initData"));
                }
            } else if fields.insert(k, v).is_some() {
                return Err(crypto_err("duplicate key in initData"));
            }
        }
    }

    let hash_hex = received_hash.ok_or_else(|| crypto_err("missing hash in initData"))?;
    let hash_bytes = hex::decode(&hash_hex).map_err(|_| crypto_err("invalid hex hash in initData"))?;
    let dcs = fields.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n");

    let mut sk_mac = <HmacSha256 as Mac>::new_from_slice(b"WebAppData").map_err(crypto_err)?;
    sk_mac.update(bot_token.as_bytes());
    let secret_key = sk_mac.finalize().into_bytes();

    let mut check_mac = <HmacSha256 as Mac>::new_from_slice(&secret_key).map_err(crypto_err)?;
    check_mac.update(dcs.as_bytes());
    let expected = check_mac.finalize().into_bytes();

    if expected.len() != hash_bytes.len() || !bool::from(expected.as_slice().ct_eq(hash_bytes.as_slice())) {
        return Err(crypto_err("Telegram WebApp initData signature verification failed"));
    }

    if let Some(limit) = max_age {
        let ad_str = fields.get("auth_date").ok_or_else(|| crypto_err("missing auth_date in initData"))?;
        let ad: u64 = ad_str.parse().map_err(|_| crypto_err("invalid auth_date"))?;
        let now = now_unix();
        if now.saturating_sub(ad) > limit || ad > now.saturating_add(MAX_CLOCK_SKEW) {
            return Err(crypto_err("Telegram WebApp initData expired or invalid auth_date"));
        }
    }

    let out = PyDict::new(py);
    for (k, v) in fields {
        if (k == "user" || k == "receiver" || k == "chat") && v.starts_with('{') {
            if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&v) {
                out.set_item(k, json_to_py(py, &parsed)?)?;
                continue;
            }
        }
        if k == "auth_date" || k == "can_send_after" {
            if let Ok(n) = v.parse::<i64>() { out.set_item(k, n)?; continue; }
        }
        out.set_item(k, v)?;
    }
    Ok(out.into_any().unbind())
}

#[pyfunction]
#[pyo3(signature = (auth_data, bot_token, max_age=86400))]
fn verify_login_widget(auth_data: &Bound<'_, PyDict>, bot_token: &str, max_age: Option<u64>) -> PyResult<bool> {
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    let mut received_hash: Option<String> = None;

    for (k_any, v_any) in auth_data.iter() {
        let k = k_any.extract::<String>()?;
        if v_any.is_none() { continue; }
        let v = v_any.str()?.extract::<String>()?;
        if k == "hash" { received_hash = Some(v); } else { fields.insert(k, v); }
    }

    let Some(hash_hex) = received_hash else { return Ok(false); };
    let Ok(hash_bytes) = hex::decode(&hash_hex) else { return Ok(false); };

    let dcs = fields.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n");
    let secret_key = Sha256::digest(bot_token.as_bytes());
    let mut mac = <HmacSha256 as Mac>::new_from_slice(&secret_key).map_err(crypto_err)?;
    mac.update(dcs.as_bytes());
    let expected = mac.finalize().into_bytes();

    if expected.len() != hash_bytes.len() || !bool::from(expected.as_slice().ct_eq(hash_bytes.as_slice())) {
        return Ok(false);
    }

    if let Some(limit) = max_age {
        let Some(ad_str) = fields.get("auth_date") else { return Ok(false); };
        let Ok(ad) = ad_str.parse::<u64>() else { return Ok(false); };
        let now = now_unix();
        if now.saturating_sub(ad) > limit || ad > now.saturating_add(MAX_CLOCK_SKEW) {
            return Ok(false);
        }
    }
    Ok(true)
}

// ─── 11. CSPRNG & Encodings ──────────────────────────────────────────────────

#[pyfunction]
fn random_bytes<'py>(py: Python<'py>, length: usize) -> PyResult<Bound<'py, PyBytes>> {
    if length > MAX_RANDOM_LEN { return Err(crypto_err("random_bytes length exceeds 64 MiB limit")); }
    PyBytes::new_with(py, length, |buf| { OsRng.fill_bytes(buf); Ok(()) })
}
#[pyfunction]
#[pyo3(signature = (nbytes=32))]
fn token_hex(nbytes: usize) -> PyResult<String> {
    if nbytes > MAX_RANDOM_LEN { return Err(crypto_err("token_hex nbytes exceeds 64 MiB limit")); }
    Ok(hex::encode(fill_random(nbytes)))
}
#[pyfunction]
#[pyo3(signature = (nbytes=32))]
fn token_urlsafe(nbytes: usize) -> PyResult<String> {
    if nbytes > MAX_RANDOM_LEN { return Err(crypto_err("token_urlsafe nbytes exceeds 64 MiB limit")); }
    Ok(B64_URL.encode(fill_random(nbytes)))
}
#[pyfunction] fn b64encode(data: &Bound<'_, PyAny>) -> PyResult<String> { Ok(B64_STD.encode(extract_bytes_like(data)?)) }
#[pyfunction] fn b64decode<'py>(py: Python<'py>, encoded: &str) -> PyResult<Bound<'py, PyBytes>> { Ok(PyBytes::new(py, &B64_STD.decode(encoded.trim()).map_err(crypto_err)?)) }
#[pyfunction] fn b64url_encode(data: &Bound<'_, PyAny>) -> PyResult<String> { Ok(B64_URL.encode(extract_bytes_like(data)?)) }
#[pyfunction] fn b64url_decode<'py>(py: Python<'py>, encoded: &str) -> PyResult<Bound<'py, PyBytes>> { Ok(PyBytes::new(py, &B64_URL.decode(encoded.trim().trim_end_matches('=')).map_err(crypto_err)?)) }
#[pyfunction] fn hex_encode(data: &Bound<'_, PyAny>) -> PyResult<String> { Ok(hex::encode(extract_bytes_like(data)?)) }
#[pyfunction] fn hex_decode<'py>(py: Python<'py>, encoded: &str) -> PyResult<Bound<'py, PyBytes>> { Ok(PyBytes::new(py, &hex::decode(encoded.trim()).map_err(crypto_err)?)) }

// ─── Submodule Registration ──────────────────────────────────────────────────

pub fn register_crypto_submodule(py: Python<'_>, parent: &Bound<'_, PyModule>) -> PyResult<()> {
    let sub = PyModule::new(py, "crypto")?;
    sub.add("CryptoError", py.get_type::<CryptoError>())?;

    // Symmetric
    sub.add_class::<AesGcm>()?;
    sub.add_class::<AesCbc>()?;
    sub.add_class::<AesCtr>()?;
    sub.add_class::<Fernet>()?;
    sub.add_class::<ChaCha20Poly1305>()?;
    sub.add_class::<XChaCha20Poly1305>()?;
    sub.add_class::<SecretBox>()?;

    // Asymmetric
    sub.add_class::<RsaPrivateKey>()?;
    sub.add_class::<RsaPublicKey>()?;
    sub.add_class::<P256PrivateKey>()?;
    sub.add_class::<P256PublicKey>()?;
    sub.add_class::<Secp256k1PrivateKey>()?;
    sub.add_class::<Secp256k1PublicKey>()?;
    sub.add_class::<Ed25519PrivateKey>()?;
    sub.add_class::<Ed25519PublicKey>()?;
    sub.add_class::<X25519PrivateKey>()?;
    sub.add_class::<X25519PublicKey>()?;

    // Streaming Hasher & X.509
    sub.add_class::<Hasher>()?;
    sub.add_function(wrap_pyfunction!(generate_self_signed_cert, &sub)?)?;
    sub.add_function(wrap_pyfunction!(parse_x509_cert, &sub)?)?;

    // Password Hashing & KDFs
    sub.add_function(wrap_pyfunction!(argon2_hash, &sub)?)?;
    sub.add_function(wrap_pyfunction!(argon2_verify, &sub)?)?;
    sub.add_function(wrap_pyfunction!(bcrypt_hash, &sub)?)?;
    sub.add_function(wrap_pyfunction!(bcrypt_verify, &sub)?)?;
    sub.add_function(wrap_pyfunction!(scrypt_kdf, &sub)?)?;
    sub.add_function(wrap_pyfunction!(pbkdf2_sha256, &sub)?)?;
    sub.add_function(wrap_pyfunction!(pbkdf2_sha512, &sub)?)?;
    sub.add_function(wrap_pyfunction!(hkdf_sha256, &sub)?)?;
    sub.add_function(wrap_pyfunction!(hkdf_sha512, &sub)?)?;

    // Digests & MACs
    sub.add_function(wrap_pyfunction!(sha256, &sub)?)?;
    sub.add_function(wrap_pyfunction!(sha384, &sub)?)?;
    sub.add_function(wrap_pyfunction!(sha512, &sub)?)?;
    sub.add_function(wrap_pyfunction!(sha3_256, &sub)?)?;
    sub.add_function(wrap_pyfunction!(sha3_512, &sub)?)?;
    sub.add_function(wrap_pyfunction!(blake2b, &sub)?)?;
    sub.add_function(wrap_pyfunction!(blake2s, &sub)?)?;
    sub.add_function(wrap_pyfunction!(py_sha1, &sub)?)?;
    sub.add_function(wrap_pyfunction!(py_md5, &sub)?)?;
    sub.add_function(wrap_pyfunction!(py_blake3, &sub)?)?;
    sub.add_function(wrap_pyfunction!(blake3_keyed, &sub)?)?;
    sub.add_function(wrap_pyfunction!(blake3_derive_key, &sub)?)?;
    sub.add_function(wrap_pyfunction!(hexdigest, &sub)?)?;
    sub.add_function(wrap_pyfunction!(hmac_sha256, &sub)?)?;
    sub.add_function(wrap_pyfunction!(hmac_sha512, &sub)?)?;
    sub.add_function(wrap_pyfunction!(hmac_sha1, &sub)?)?;
    sub.add_function(wrap_pyfunction!(hmac_verify, &sub)?)?;
    sub.add_function(wrap_pyfunction!(constant_time_eq, &sub)?)?;

    // JWT & Telegram Auth
    sub.add_function(wrap_pyfunction!(jwt_encode, &sub)?)?;
    sub.add_function(wrap_pyfunction!(jwt_decode, &sub)?)?;
    sub.add_function(wrap_pyfunction!(verify_webapp_init_data, &sub)?)?;
    sub.add_function(wrap_pyfunction!(verify_login_widget, &sub)?)?;

    // CSPRNG & Encodings
    sub.add_function(wrap_pyfunction!(random_bytes, &sub)?)?;
    sub.add_function(wrap_pyfunction!(token_hex, &sub)?)?;
    sub.add_function(wrap_pyfunction!(token_urlsafe, &sub)?)?;
    sub.add_function(wrap_pyfunction!(b64encode, &sub)?)?;
    sub.add_function(wrap_pyfunction!(b64decode, &sub)?)?;
    sub.add_function(wrap_pyfunction!(b64url_encode, &sub)?)?;
    sub.add_function(wrap_pyfunction!(b64url_decode, &sub)?)?;
    sub.add_function(wrap_pyfunction!(hex_encode, &sub)?)?;
    sub.add_function(wrap_pyfunction!(hex_decode, &sub)?)?;

    parent.add_submodule(&sub)?;
    Ok(())
}
