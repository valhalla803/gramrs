"""Full verification suite for `gramrs.crypto` (AEAD, CBC/CTR, Fernet, RSA, P-256, secp256k1, Ed25519, X25519, X.509, Streaming Hasher, Argon2/bcrypt/scrypt, JWT, Telegram Auth)."""
import time
import urllib.parse
from gramrs import crypto

def main() -> None:
    # 1. AEAD + CBC + CTR + Fernet + SecretBox
    for cls in (crypto.AesGcm, crypto.ChaCha20Poly1305, crypto.XChaCha20Poly1305):
        box = cls(cls.generate_key())
        s = box.seal(b"hello gramrs", aad=b"hdr")
        assert box.open(s, aad=b"hdr") == b"hello gramrs"

    iv = crypto.random_bytes(16)
    cbc = crypto.AesCbc(crypto.AesCbc.generate_key(256))
    assert cbc.decrypt(cbc.encrypt(b"cbc secret message", iv), iv) == b"cbc secret message"

    ctr = crypto.AesCtr(crypto.AesCtr.generate_key(256))
    assert ctr.decrypt(ctr.encrypt(b"ctr stream payload", iv), iv) == b"ctr stream payload"

    f = crypto.Fernet(crypto.Fernet.generate_key())
    assert f.decrypt(f.encrypt("fernet compatible"), ttl=60) == b"fernet compatible"

    sb = crypto.SecretBox(crypto.SecretBox.generate_key())
    assert sb.decrypt(sb.encrypt("secretbox"), ttl=60) == b"secretbox"

    # 2. RSA (OAEP, PSS, PKCS#1 v1.5, PEM round-trip, JWT RS256)
    rsa_sk = crypto.RsaPrivateKey.generate(2048)
    rsa_pk = crypto.RsaPublicKey.from_pem(rsa_sk.public_key().to_pem())
    assert rsa_sk.bits == 2048
    assert rsa_sk.decrypt_oaep(rsa_pk.encrypt_oaep(b"oaep test")) == b"oaep test"
    assert rsa_pk.verify_pss(b"pss msg", rsa_sk.sign_pss(b"pss msg"))
    assert rsa_pk.verify_pkcs1v15(b"pkcs1 msg", rsa_sk.sign_pkcs1v15(b"pkcs1 msg"))
    j_rs = crypto.jwt_encode({"sub": "rsa"}, rsa_sk, alg="RS256", exp_seconds=60)
    assert crypto.jwt_decode(j_rs, rsa_pk, alg="RS256")["sub"] == "rsa"

    # 3. P-256 (ECDSA + ECDH + PEM + JWT ES256) & secp256k1
    p_a, p_b = crypto.P256PrivateKey.generate(), crypto.P256PrivateKey.generate()
    p_pk = crypto.P256PublicKey.from_pem(p_a.public_key().to_pem())
    assert p_pk.verify(b"ecdsa", p_a.sign(b"ecdsa"))
    assert p_pk.verify(b"ecdsa", p_a.sign_der(b"ecdsa"))
    assert p_a.diffie_hellman(p_b.public_key()) == p_b.diffie_hellman(p_a.public_key())
    j_es = crypto.jwt_encode({"sub": "es256"}, p_a, alg="ES256", exp_seconds=60)
    assert crypto.jwt_decode(j_es, p_pk, alg="ES256")["sub"] == "es256"

    k_a, k_b = crypto.Secp256k1PrivateKey.generate(), crypto.Secp256k1PrivateKey.generate()
    assert k_a.public_key().verify(b"btc", k_a.sign(b"btc"))
    assert k_a.diffie_hellman(k_b.public_key()) == k_b.diffie_hellman(k_a.public_key())

    # 4. Ed25519 + X25519 + JWT EdDSA
    ed_sk = crypto.Ed25519PrivateKey.generate()
    ed_pk = ed_sk.public_key()
    assert ed_pk.verify(b"ed", ed_sk.sign(b"ed"))
    j_ed = crypto.jwt_encode({"sub": "ed"}, ed_sk, alg="EdDSA", exp_seconds=60)
    assert crypto.jwt_decode(j_ed, ed_pk, alg="EdDSA")["sub"] == "ed"

    x_a, x_b = crypto.X25519PrivateKey.generate(), crypto.X25519PrivateKey.generate()
    assert x_a.diffie_hellman(x_b.public_key()) == x_b.diffie_hellman(x_a.public_key())

    # 5. X.509 self-signed cert + parser
    cert = crypto.generate_self_signed_cert("gramrs.local", ["gramrs.local", "api.gramrs.local"], 30)
    info = crypto.parse_x509_cert(cert["cert_pem"])
    assert "gramrs.local" in info["subject"]
    assert "api.gramrs.local" in info["san_dns"]

    # 6. Streaming Hasher + SHA-3 + BLAKE2 + BLAKE3
    h = crypto.Hasher("sha3_256")
    h.update(b"hello ")
    h.update(b"world")
    assert h.digest() == crypto.sha3_256(b"hello world")
    assert len(crypto.blake2b(b"test")) == 64
    assert len(crypto.blake2s(b"test")) == 32
    assert len(crypto.blake3(b"test")) == 32

    # 7. Argon2id + bcrypt + scrypt + PBKDF2 + HKDF
    a2 = crypto.argon2_hash("pw123")
    assert crypto.argon2_verify("pw123", a2)
    bc = crypto.bcrypt_hash("pw123", cost=4)
    assert crypto.bcrypt_verify("pw123", bc)
    assert len(crypto.scrypt_kdf("pw123", b"salt", log_n=10, r=8, p=1, dklen=32)) == 32
    assert len(crypto.pbkdf2_sha256("pw123", b"salt", iterations=1000, dklen=32)) == 32
    assert len(crypto.hkdf_sha256(b"ikm", salt=b"s", info=b"i", length=32)) == 32

    # 8. Telegram WebApp initData
    bot_token = "123456:TEST_TOKEN"
    auth_date = str(int(time.time()))
    user_json = '{"id":12345,"first_name":"Ahmed"}'
    dcs = f"auth_date={auth_date}\nuser={user_json}"
    sk_wa = crypto.hmac_sha256(b"WebAppData", bot_token)
    sig_hex = crypto.hex_encode(crypto.hmac_sha256(sk_wa, dcs))
    init_data = urllib.parse.urlencode({"auth_date": auth_date, "user": user_json, "hash": sig_hex})
    assert crypto.verify_webapp_init_data(init_data, bot_token)["user"]["id"] == 12345

    print("ALL FULL gramrs.crypto TESTS PASSED!")

if __name__ == "__main__":
    main()
