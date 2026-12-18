use crate::client::TelegramClient;
use crate::errors::{GramError, GramResult};
use crate::session::b64url_encode;
use crate::types::{QrLoginToken, SentCodeInfo, UserInfo};
use crate::waiter::{WaiterKind, WaiterSpec};
use gramrs_crypto::{check_dh_prime_and_g, check_g_a_or_b, sha256};
use gramrs_tl::{enums, functions, types};
use num_bigint::BigUint;
use rand::Rng;
use sha2::{Digest, Sha512};
use std::time::Duration;

/// Pure-Rust HMAC-SHA512 using `sha2::Sha512`.
pub fn hmac_sha512(key: &[u8], data: &[u8]) -> [u8; 64] {
    const BLOCK: usize = 128;
    let mut k = [0u8; BLOCK];
    if key.len() > BLOCK {
        let hashed = Sha512::digest(key);
        k[..64].copy_from_slice(&hashed);
    } else {
        k[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; BLOCK];
    let mut opad = [0x5cu8; BLOCK];
    for i in 0..BLOCK {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }

    let mut inner = Sha512::new();
    inner.update(ipad);
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha512::new();
    outer.update(opad);
    outer.update(inner_hash);
    let out = outer.finalize();

    let mut result = [0u8; 64];
    result.copy_from_slice(&out);
    result
}

/// Pure-Rust PBKDF2-HMAC-SHA512 producing a 64-byte derived key (single block, dkLen = 64).
pub fn pbkdf2_hmac_sha512(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 64] {
    let mut salt_block = Vec::with_capacity(salt.len() + 4);
    salt_block.extend_from_slice(salt);
    salt_block.extend_from_slice(&1u32.to_be_bytes());

    let mut u = hmac_sha512(password, &salt_block);
    let mut acc = u;
    for _ in 1..iterations {
        u = hmac_sha512(password, &u);
        for i in 0..64 {
            acc[i] ^= u[i];
        }
    }
    acc
}

fn sh(data: &[u8], salt: &[u8]) -> [u8; 32] {
    sha256(&[salt, data, salt])
}

fn pad256(n: &BigUint) -> Vec<u8> {
    let bytes = n.to_bytes_be();
    if bytes.len() >= 256 {
        bytes[bytes.len() - 256..].to_vec()
    } else {
        let mut out = vec![0u8; 256 - bytes.len()];
        out.extend_from_slice(&bytes);
        out
    }
}

/// Computes Telegram 2FA SRP `InputCheckPasswordSRP` completely in pure Rust.
pub fn compute_srp_check(
    pwd: &types::account::Password,
    password: &str,
) -> GramResult<enums::InputCheckPasswordSRP> {
    let srp_id = pwd
        .srp_id
        .ok_or_else(|| GramError::Protocol("account.password missing srp_id".to_string()))?;
    let srp_b_bytes = pwd
        .srp_B
        .as_ref()
        .ok_or_else(|| GramError::Protocol("account.password missing srp_B".to_string()))?;

    let algo = match pwd.current_algo.as_ref() {
        Some(
            enums::PasswordKdfAlgo::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow(
                a,
            ),
        ) => a,
        _ => {
            return Err(GramError::Protocol(
                "unsupported 2FA password KDF algorithm".to_string(),
            ));
        }
    };

    let p = BigUint::from_bytes_be(&algo.p);
    let g_u32 = u32::try_from(algo.g)
        .map_err(|_| GramError::Protocol(format!("invalid SRP generator g={}", algo.g)))?;
    check_dh_prime_and_g(&p, g_u32).map_err(GramError::Protocol)?;

    let g = BigUint::from(g_u32);
    let g_b = BigUint::from_bytes_be(srp_b_bytes);
    check_g_a_or_b(&g_b, &p, "srp_B").map_err(GramError::Protocol)?;

    let p_bytes = pad256(&p);
    let g_bytes = pad256(&g);
    let gb_bytes = pad256(&g_b);

    let k = BigUint::from_bytes_be(&sha256(&[&p_bytes, &g_bytes]));

    // PH1 = SH(SH(password, salt1), salt2)
    let ph1 = sh(&sh(password.as_bytes(), &algo.salt1), &algo.salt2);
    // PH2 = SH(PBKDF2-HMAC-SHA512(PH1, salt1, 100000), salt2)
    let pbkdf = pbkdf2_hmac_sha512(&ph1, &algo.salt1, 100_000);
    let ph2 = sh(&pbkdf, &algo.salt2);
    let x = BigUint::from_bytes_be(&ph2);
    let v = g.modpow(&x, &p);

    // Random 256-byte ephemeral secret `a`
    let mut a_raw = [0u8; 256];
    rand::rng().fill_bytes(&mut a_raw);
    let a_num = BigUint::from_bytes_be(&a_raw);

    let g_a = g.modpow(&a_num, &p);
    check_g_a_or_b(&g_a, &p, "srp_A").map_err(GramError::Protocol)?;
    let ga_bytes = pad256(&g_a);

    let u = BigUint::from_bytes_be(&sha256(&[&ga_bytes, &gb_bytes]));
    if u == BigUint::ZERO {
        return Err(GramError::Protocol("SRP u parameter evaluated to zero".to_string()));
    }

    let k_v = (&k * &v) % &p;
    let t = (&g_b + &p - k_v) % &p;
    let exp = &a_num + &u * &x;
    let s_a = t.modpow(&exp, &p);
    let k_a = sha256(&[&pad256(&s_a)]);

    let h_p = sha256(&[&p_bytes]);
    let h_g = sha256(&[&g_bytes]);
    let mut h_xor = [0u8; 32];
    for i in 0..32 {
        h_xor[i] = h_p[i] ^ h_g[i];
    }
    let h_s1 = sha256(&[&algo.salt1]);
    let h_s2 = sha256(&[&algo.salt2]);
    let m1 = sha256(&[&h_xor, &h_s1, &h_s2, &ga_bytes, &gb_bytes, &k_a]);

    Ok(enums::InputCheckPasswordSRP::InputCheckPasswordSRP(
        Box::new(types::InputCheckPasswordSRP {
            srp_id,
            A: ga_bytes,
            M1: m1.to_vec(),
        }),
    ))
}

impl TelegramClient {
    /// Requests a login verification code for a userbot phone number (auto-handles `PHONE_MIGRATE_X`).
    pub async fn send_code(&self, phone_number: &str) -> GramResult<SentCodeInfo> {
        let req = functions::auth::SendCode {
            phone_number: phone_number.to_string(),
            api_id: self.api_id(),
            api_hash: self.api_hash().to_string(),
            settings: enums::CodeSettings::CodeSettings(Box::new(types::CodeSettings {
                allow_flashcall: false,
                current_number: false,
                allow_app_hash: false,
                allow_missed_call: false,
                allow_firebase: false,
                unknown_number: false,
                logout_tokens: None,
                token: None,
                app_sandbox: None,
            })),
        };

        let resp = self.invoke_typed(&req).await?;
        match resp {
            enums::auth::SentCode::SentCode(sc) => Ok(SentCodeInfo {
                phone_code_hash: sc.phone_code_hash,
                code_type: format!("{:?}", sc.r#type),
                next_type: sc.next_type.map(|t| format!("{t:?}")),
                timeout: sc.timeout,
            }),
            enums::auth::SentCode::SentCodeSuccess(s) => {
                let _ = self.store_authorization(&s.authorization);
                Ok(SentCodeInfo {
                    phone_code_hash: String::new(),
                    code_type: "already_authorized".to_string(),
                    next_type: None,
                    timeout: None,
                })
            }
            enums::auth::SentCode::SentCodePaymentRequired(p) => Ok(SentCodeInfo {
                phone_code_hash: p.phone_code_hash,
                code_type: "payment_required".to_string(),
                next_type: None,
                timeout: None,
            }),
        }
    }

    /// Re-sends a login verification code.
    pub async fn resend_code(
        &self,
        phone_number: &str,
        phone_code_hash: &str,
    ) -> GramResult<SentCodeInfo> {
        let req = functions::auth::ResendCode {
            phone_number: phone_number.to_string(),
            phone_code_hash: phone_code_hash.to_string(),
            reason: None,
        };
        let resp = self.invoke_typed(&req).await?;
        match resp {
            enums::auth::SentCode::SentCode(sc) => Ok(SentCodeInfo {
                phone_code_hash: sc.phone_code_hash,
                code_type: format!("{:?}", sc.r#type),
                next_type: sc.next_type.map(|t| format!("{t:?}")),
                timeout: sc.timeout,
            }),
            enums::auth::SentCode::SentCodeSuccess(s) => {
                let _ = self.store_authorization(&s.authorization);
                Ok(SentCodeInfo {
                    phone_code_hash: String::new(),
                    code_type: "already_authorized".to_string(),
                    next_type: None,
                    timeout: None,
                })
            }
            enums::auth::SentCode::SentCodePaymentRequired(p) => Ok(SentCodeInfo {
                phone_code_hash: p.phone_code_hash,
                code_type: "payment_required".to_string(),
                next_type: None,
                timeout: None,
            }),
        }
    }

    /// Signs in a userbot with `phone_number`, `phone_code_hash`, and `phone_code`.
    /// Returns `Err(GramError::SessionPasswordNeeded)` when 2FA is enabled.
    pub async fn sign_in(
        &self,
        phone_number: &str,
        phone_code_hash: &str,
        phone_code: &str,
    ) -> GramResult<UserInfo> {
        let req = functions::auth::SignIn {
            phone_number: phone_number.to_string(),
            phone_code_hash: phone_code_hash.to_string(),
            phone_code: Some(phone_code.to_string()),
            email_verification: None,
        };
        let auth = self.invoke_typed(&req).await?;
        self.store_authorization(&auth)
    }

    /// Completes 2FA login using pure-Rust SRP (`account.getPassword` + `auth.checkPassword`).
    pub async fn check_password(&self, password: &str) -> GramResult<UserInfo> {
        let pwd_enum = self.invoke_typed(&functions::account::GetPassword {}).await?;
        let enums::account::Password::Password(pwd) = pwd_enum;
        let srp = compute_srp_check(&pwd, password)?;
        let auth = self
            .invoke_typed(&functions::auth::CheckPassword { password: srp })
            .await?;
        self.store_authorization(&auth)
    }

    /// Starts QR code login and returns the `tg://login?token=...` URL and expiry timestamp.
    pub async fn qr_login_start(&self, except_ids: Vec<i64>) -> GramResult<QrLoginToken> {
        let req = functions::auth::ExportLoginToken {
            api_id: self.api_id(),
            api_hash: self.api_hash().to_string(),
            except_ids,
        };
        let resp = self.invoke_typed(&req).await?;
        match resp {
            enums::auth::LoginToken::LoginToken(lt) => {
                let encoded = b64url_encode(&lt.token);
                Ok(QrLoginToken {
                    token: lt.token,
                    url: format!("tg://login?token={encoded}"),
                    expires: lt.expires,
                })
            }
            enums::auth::LoginToken::LoginTokenMigrateTo(m) => {
                self.migrate_to_dc(m.dc_id).await?;
                let imported = self
                    .invoke_typed(&functions::auth::ImportLoginToken { token: m.token })
                    .await?;
                match imported {
                    enums::auth::LoginToken::LoginTokenSuccess(s) => {
                        let _ = self.store_authorization(&s.authorization);
                        Ok(QrLoginToken {
                            token: Vec::new(),
                            url: String::new(),
                            expires: 0,
                        })
                    }
                    enums::auth::LoginToken::LoginToken(lt) => {
                        let encoded = b64url_encode(&lt.token);
                        Ok(QrLoginToken {
                            token: lt.token,
                            url: format!("tg://login?token={encoded}"),
                            expires: lt.expires,
                        })
                    }
                    _ => Err(GramError::Protocol(
                        "unexpected QR login token migration response".to_string(),
                    )),
                }
            }
            enums::auth::LoginToken::LoginTokenSuccess(s) => {
                let _ = self.store_authorization(&s.authorization);
                Ok(QrLoginToken {
                    token: Vec::new(),
                    url: String::new(),
                    expires: 0,
                })
            }
        }
    }

    /// Waits for the user to scan the QR login code (`UpdateLoginToken`), then finalizes login.
    pub async fn qr_login_wait(&self, timeout_secs: u64) -> GramResult<UserInfo> {
        let spec = WaiterSpec {
            chat_id: None,
            user_id: None,
            kind: WaiterKind::LoginToken,
            filter: None,
            exclusive: true,
        };
        let _ = self
            .waiters()
            .wait_for(spec, Duration::from_secs(timeout_secs))
            .await?;

        let req = functions::auth::ExportLoginToken {
            api_id: self.api_id(),
            api_hash: self.api_hash().to_string(),
            except_ids: Vec::new(),
        };
        let resp = self.invoke_typed(&req).await?;
        match resp {
            enums::auth::LoginToken::LoginTokenSuccess(s) => {
                self.store_authorization(&s.authorization)
            }
            enums::auth::LoginToken::LoginTokenMigrateTo(m) => {
                self.migrate_to_dc(m.dc_id).await?;
                let imported = self
                    .invoke_typed(&functions::auth::ImportLoginToken { token: m.token })
                    .await?;
                match imported {
                    enums::auth::LoginToken::LoginTokenSuccess(s) => {
                        self.store_authorization(&s.authorization)
                    }
                    _ => Err(GramError::Protocol(
                        "QR login did not complete after DC migration".to_string(),
                    )),
                }
            }
            enums::auth::LoginToken::LoginToken(_) => Err(GramError::Protocol(
                "QR login token was not yet accepted by mobile client".to_string(),
            )),
        }
    }

    /// Signs out of the current Telegram session.
    pub async fn log_out(&self) -> GramResult<bool> {
        let _ = self.invoke_typed(&functions::auth::LogOut {}).await?;
        self.clear_local_auth();
        Ok(true)
    }

    /// Exports the current session as a portable URL-safe Base64 string.
    pub async fn export_session_string(&self) -> GramResult<String> {
        self.session_string_snapshot().await
    }
}
