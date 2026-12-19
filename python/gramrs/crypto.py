"""Complete Pure-Rust Cryptography Suite (`gramrs.crypto`)."""

from . import gramrs as _ext

_c = _ext.crypto

CryptoError = _c.CryptoError
AesGcm = _c.AesGcm
AesCbc = _c.AesCbc
AesCtr = _c.AesCtr
Fernet = _c.Fernet
ChaCha20Poly1305 = _c.ChaCha20Poly1305
XChaCha20Poly1305 = _c.XChaCha20Poly1305
SecretBox = _c.SecretBox
RsaPrivateKey = _c.RsaPrivateKey
RsaPublicKey = _c.RsaPublicKey
P256PrivateKey = _c.P256PrivateKey
P256PublicKey = _c.P256PublicKey
Secp256k1PrivateKey = _c.Secp256k1PrivateKey
Secp256k1PublicKey = _c.Secp256k1PublicKey
Ed25519PrivateKey = _c.Ed25519PrivateKey
Ed25519PublicKey = _c.Ed25519PublicKey
X25519PrivateKey = _c.X25519PrivateKey
X25519PublicKey = _c.X25519PublicKey
Hasher = _c.Hasher
generate_self_signed_cert = _c.generate_self_signed_cert
parse_x509_cert = _c.parse_x509_cert
argon2_hash = _c.argon2_hash
argon2_verify = _c.argon2_verify
bcrypt_hash = _c.bcrypt_hash
bcrypt_verify = _c.bcrypt_verify
scrypt_kdf = _c.scrypt_kdf
pbkdf2_sha256 = _c.pbkdf2_sha256
pbkdf2_sha512 = _c.pbkdf2_sha512
hkdf_sha256 = _c.hkdf_sha256
hkdf_sha512 = _c.hkdf_sha512
sha256 = _c.sha256
sha384 = _c.sha384
sha512 = _c.sha512
sha3_256 = _c.sha3_256
sha3_512 = _c.sha3_512
blake2b = _c.blake2b
blake2s = _c.blake2s
sha1 = _c.sha1
md5 = _c.md5
blake3 = _c.blake3
blake3_keyed = _c.blake3_keyed
blake3_derive_key = _c.blake3_derive_key
hexdigest = _c.hexdigest
hmac_sha256 = _c.hmac_sha256
hmac_sha512 = _c.hmac_sha512
hmac_sha1 = _c.hmac_sha1
hmac_verify = _c.hmac_verify
constant_time_eq = _c.constant_time_eq
jwt_encode = _c.jwt_encode
jwt_decode = _c.jwt_decode
verify_webapp_init_data = _c.verify_webapp_init_data
verify_login_widget = _c.verify_login_widget
random_bytes = _c.random_bytes
token_hex = _c.token_hex
token_urlsafe = _c.token_urlsafe
b64encode = _c.b64encode
b64decode = _c.b64decode
b64url_encode = _c.b64url_encode
b64url_decode = _c.b64url_decode
hex_encode = _c.hex_encode
hex_decode = _c.hex_decode

__all__ = [
    "CryptoError",
    "AesGcm",
    "AesCbc",
    "AesCtr",
    "Fernet",
    "ChaCha20Poly1305",
    "XChaCha20Poly1305",
    "SecretBox",
    "RsaPrivateKey",
    "RsaPublicKey",
    "P256PrivateKey",
    "P256PublicKey",
    "Secp256k1PrivateKey",
    "Secp256k1PublicKey",
    "Ed25519PrivateKey",
    "Ed25519PublicKey",
    "X25519PrivateKey",
    "X25519PublicKey",
    "Hasher",
    "generate_self_signed_cert",
    "parse_x509_cert",
    "argon2_hash",
    "argon2_verify",
    "bcrypt_hash",
    "bcrypt_verify",
    "scrypt_kdf",
    "pbkdf2_sha256",
    "pbkdf2_sha512",
    "hkdf_sha256",
    "hkdf_sha512",
    "sha256",
    "sha384",
    "sha512",
    "sha3_256",
    "sha3_512",
    "blake2b",
    "blake2s",
    "sha1",
    "md5",
    "blake3",
    "blake3_keyed",
    "blake3_derive_key",
    "hexdigest",
    "hmac_sha256",
    "hmac_sha512",
    "hmac_sha1",
    "hmac_verify",
    "constant_time_eq",
    "jwt_encode",
    "jwt_decode",
    "verify_webapp_init_data",
    "verify_login_widget",
    "random_bytes",
    "token_hex",
    "token_urlsafe",
    "b64encode",
    "b64decode",
    "b64url_encode",
    "b64url_decode",
    "hex_encode",
    "hex_decode",
]
