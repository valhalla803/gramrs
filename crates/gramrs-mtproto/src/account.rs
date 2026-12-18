use std::path::Path;

use gramrs_tl::{enums, functions, types};
use num_bigint::BigUint;
use rand::Rng;
use sha2::{Digest, Sha256};

use crate::auth::{compute_srp_check, pbkdf2_hmac_sha512};
use crate::client::TelegramClient;
use crate::errors::{GramError, GramResult};
use crate::file_id::{encode_file_id, encode_file_unique_id};
use crate::media::MediaInfo;
use crate::types::{AuthorizationInfo, BirthdayInfo, EmojiStatusInfo, PeerRef, PhotoInfo};

fn sha256_multi(parts: &[&[u8]]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    for p in parts {
        hasher.update(p);
    }
    hasher.finalize().into()
}

fn biguint_to_256_be(n: &BigUint) -> Vec<u8> {
    let raw = n.to_bytes_be();
    if raw.len() >= 256 {
        raw[raw.len() - 256..].to_vec()
    } else {
        let mut out = vec![0u8; 256 - raw.len()];
        out.extend_from_slice(&raw);
        out
    }
}

fn json_value_to_string(v: &enums::JSONValue) -> String {
    match v {
        enums::JSONValue::JsonNull => "null".to_string(),
        enums::JSONValue::JsonBool(b) => if b.value { "true" } else { "false" }.to_string(),
        enums::JSONValue::JsonNumber(n) => {
            if n.value.fract() == 0.0 && n.value.is_finite() {
                format!("{}", n.value as i64)
            } else {
                format!("{}", n.value)
            }
        }
        enums::JSONValue::JsonString(s) => {
            let escaped = s
                .value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\t', "\\t");
            format!("\"{escaped}\"")
        }
        enums::JSONValue::JsonArray(arr) => {
            let items: Vec<String> = arr.value.iter().map(json_value_to_string).collect();
            format!("[{}]", items.join(","))
        }
        enums::JSONValue::JsonObject(obj) => {
            let pairs: Vec<String> = obj
                .value
                .iter()
                .map(|kv| {
                    let enums::JSONObjectValue::JsonObjectValue(entry) = kv;
                    let k = entry.key.replace('\\', "\\\\").replace('"', "\\\"");
                    format!("\"{k}\":{}", json_value_to_string(&entry.value))
                })
                .collect();
            format!("{{{}}}", pairs.join(","))
        }
    }
}

fn photo_from_tl(photo: &enums::Photo) -> Option<PhotoInfo> {
    match photo {
        enums::Photo::Photo(p) => {
            let media = MediaInfo {
                kind: "photo".to_string(),
                id: p.id,
                access_hash: p.access_hash,
                file_reference: p.file_reference.clone(),
                dc_id: p.dc_id,
                file_name: None,
                mime_type: Some("image/jpeg".to_string()),
                size: 0,
                thumb_size: "y".to_string(),
                width: None,
                height: None,
                duration: None,
                title: None,
                performer: None,
                origin_chat_id: None,
                origin_message_id: None,
            };
            Some(PhotoInfo {
                id: p.id,
                access_hash: p.access_hash,
                file_reference: p.file_reference.clone(),
                date: p.date,
                dc_id: p.dc_id,
                has_video: p.video_sizes.as_ref().is_some_and(|v| !v.is_empty()),
                file_id: encode_file_id(&media),
                file_unique_id: encode_file_unique_id(&media),
            })
        }
        enums::Photo::PhotoEmpty(_) => None,
    }
}

fn emoji_status_from_tl(es: &enums::EmojiStatus) -> EmojiStatusInfo {
    match es {
        enums::EmojiStatus::EmojiStatusEmpty => EmojiStatusInfo::default(),
        enums::EmojiStatus::EmojiStatus(s) => EmojiStatusInfo {
            custom_emoji_id: Some(s.document_id),
            until_date: s.until,
            ..Default::default()
        },
        enums::EmojiStatus::EmojiStatusCollectible(c) => EmojiStatusInfo {
            custom_emoji_id: Some(c.document_id),
            until_date: c.until,
            collectible_id: Some(c.collectible_id),
            title: Some(c.title.clone()),
            slug: Some(c.slug.clone()),
        },
        enums::EmojiStatus::InputEmojiStatusCollectible(c) => EmojiStatusInfo {
            collectible_id: Some(c.collectible_id),
            until_date: c.until,
            ..Default::default()
        },
    }
}

impl TelegramClient {
    /// Returns all active authorized sessions for the current account.
    pub async fn get_active_sessions(&self) -> GramResult<Vec<AuthorizationInfo>> {
        let res = self
            .invoke_typed(&functions::account::GetAuthorizations {})
            .await?;
        let enums::account::Authorizations::Authorizations(auths) = res;
        Ok(auths
            .authorizations
            .into_iter()
            .map(|a| {
                let enums::Authorization::Authorization(x) = a;
                AuthorizationInfo {
                    hash: x.hash,
                    current: x.current,
                    official_app: x.official_app,
                    password_pending: x.password_pending,
                    unconfirmed: x.unconfirmed,
                    device_model: x.device_model,
                    platform: x.platform,
                    system_version: x.system_version,
                    api_id: x.api_id,
                    app_name: x.app_name,
                    app_version: x.app_version,
                    date_created: x.date_created,
                    date_active: x.date_active,
                    ip: x.ip,
                    country: x.country,
                    region: x.region,
                }
            })
            .collect())
    }

    /// Terminates a specific authorized session by its `hash`.
    pub async fn reset_session(&self, session_hash: i64) -> GramResult<bool> {
        self.invoke_typed(&functions::account::ResetAuthorization { hash: session_hash })
            .await
    }

    /// Terminates all other authorized sessions except the current one.
    pub async fn reset_sessions(&self) -> GramResult<bool> {
        self.invoke_typed(&functions::auth::ResetAuthorizations {})
            .await
    }

    /// Gets the account self-destruct inactivity period in days.
    pub async fn get_account_ttl(&self) -> GramResult<i32> {
        let res = self.invoke_typed(&functions::account::GetAccountTTL {}).await?;
        let enums::AccountDaysTTL::AccountDaysTTL(t) = res;
        Ok(t.days)
    }

    /// Sets the account self-destruct inactivity period in days.
    pub async fn set_account_ttl(&self, days: i32) -> GramResult<bool> {
        self.invoke_typed(&functions::account::SetAccountTTL {
            ttl: enums::AccountDaysTTL::AccountDaysTTL(Box::new(types::AccountDaysTTL { days })),
        })
        .await
    }

    /// Sets the inactivity TTL (in days) after which inactive sessions are automatically terminated.
    pub async fn set_session_ttl(&self, days: i32) -> GramResult<bool> {
        self.invoke_typed(&functions::account::SetAuthorizationTTL {
            authorization_ttl_days: days,
        })
        .await
    }

    /// Updates the current user's online/offline status (`offline = true` sets offline).
    pub async fn update_status(&self, offline: bool) -> GramResult<bool> {
        self.invoke_typed(&functions::account::UpdateStatus { offline })
            .await
    }

    /// Sets or clears the current user's Premium emoji status.
    pub async fn set_emoji_status(
        &self,
        custom_emoji_id: Option<i64>,
        until_date: Option<i32>,
    ) -> GramResult<bool> {
        let emoji_status = match custom_emoji_id {
            Some(doc_id) => enums::EmojiStatus::EmojiStatus(Box::new(types::EmojiStatus {
                document_id: doc_id,
                until: until_date,
            })),
            None => enums::EmojiStatus::EmojiStatusEmpty,
        };
        self.invoke_typed(&functions::account::UpdateEmojiStatus { emoji_status })
            .await
    }

    /// Fetches the list of default Telegram Premium emoji statuses.
    pub async fn get_default_emoji_statuses(&self) -> GramResult<Vec<EmojiStatusInfo>> {
        let res = self
            .invoke_typed(&functions::account::GetDefaultEmojiStatuses { hash: 0 })
            .await?;
        match res {
            enums::account::EmojiStatuses::EmojiStatuses(s) => {
                Ok(s.statuses.iter().map(emoji_status_from_tl).collect())
            }
            enums::account::EmojiStatuses::EmojiStatusesNotModified => Ok(Vec::new()),
        }
    }

    /// Updates or clears the current user's profile birthday.
    pub async fn update_birthday(&self, birthday: Option<BirthdayInfo>) -> GramResult<bool> {
        let tl_bday = birthday.map(|b| {
            enums::Birthday::Birthday(Box::new(types::Birthday {
                day: b.day,
                month: b.month,
                year: b.year,
            }))
        });
        self.invoke_typed(&functions::account::UpdateBirthday { birthday: tl_bday })
            .await
    }

    /// Links or unlinks a personal channel on the current user's profile.
    pub async fn update_personal_channel(&self, channel: Option<&PeerRef>) -> GramResult<bool> {
        let input_channel = match channel {
            Some(p) => self.resolve_input_channel(p).await?,
            None => enums::InputChannel::InputChannelEmpty,
        };
        self.invoke_typed(&functions::account::UpdatePersonalChannel {
            channel: input_channel,
        })
        .await
    }

    /// Checks whether a Telegram username is available.
    pub async fn check_username(&self, username: &str) -> GramResult<bool> {
        let clean = username.trim_start_matches('@').to_string();
        self.invoke_typed(&functions::account::CheckUsername { username: clean })
            .await
    }

    /// Returns the current 2FA cloud password hint (if set).
    pub async fn get_password_hint(&self) -> GramResult<Option<String>> {
        let pwd = self.invoke_typed(&functions::account::GetPassword {}).await?;
        let enums::account::Password::Password(p) = pwd;
        Ok(p.hint)
    }

    /// Enables a new 2FA cloud password on an account without one.
    pub async fn enable_cloud_password(
        &self,
        password: &str,
        hint: Option<String>,
        email: Option<String>,
    ) -> GramResult<bool> {
        let pwd = self.invoke_typed(&functions::account::GetPassword {}).await?;
        let enums::account::Password::Password(p) = pwd;
        let (new_algo, new_hash) = build_new_password_kdf(&p.new_algo, password)?;

        self.invoke_typed(&functions::account::UpdatePasswordSettings {
            password: enums::InputCheckPasswordSRP::InputCheckPasswordEmpty,
            new_settings: enums::account::PasswordInputSettings::PasswordInputSettings(Box::new(
                types::account::PasswordInputSettings {
                    new_algo: Some(new_algo),
                    new_password_hash: Some(new_hash),
                    hint: Some(hint.unwrap_or_default()),
                    email,
                    new_secure_settings: None,
                },
            )),
        })
        .await
    }

    /// Changes an existing 2FA cloud password.
    pub async fn change_cloud_password(
        &self,
        current_password: &str,
        new_password: &str,
        hint: Option<String>,
    ) -> GramResult<bool> {
        let pwd = self.invoke_typed(&functions::account::GetPassword {}).await?;
        let enums::account::Password::Password(p) = pwd;
        let current_check = compute_srp_check(&p, current_password)?;
        let (new_algo, new_hash) = build_new_password_kdf(&p.new_algo, new_password)?;

        self.invoke_typed(&functions::account::UpdatePasswordSettings {
            password: current_check,
            new_settings: enums::account::PasswordInputSettings::PasswordInputSettings(Box::new(
                types::account::PasswordInputSettings {
                    new_algo: Some(new_algo),
                    new_password_hash: Some(new_hash),
                    hint: Some(hint.unwrap_or_default()),
                    email: None,
                    new_secure_settings: None,
                },
            )),
        })
        .await
    }

    /// Disables the current 2FA cloud password.
    pub async fn remove_cloud_password(&self, current_password: &str) -> GramResult<bool> {
        let pwd = self.invoke_typed(&functions::account::GetPassword {}).await?;
        let enums::account::Password::Password(p) = pwd;
        let current_check = compute_srp_check(&p, current_password)?;

        self.invoke_typed(&functions::account::UpdatePasswordSettings {
            password: current_check,
            new_settings: enums::account::PasswordInputSettings::PasswordInputSettings(Box::new(
                types::account::PasswordInputSettings {
                    new_algo: Some(enums::PasswordKdfAlgo::PasswordKdfAlgoUnknown),
                    new_password_hash: Some(Vec::new()),
                    hint: Some(String::new()),
                    email: None,
                    new_secure_settings: None,
                },
            )),
        })
        .await
    }

    /// Uploads a new profile photo or profile video for the current user (or a bot).
    pub async fn set_profile_photo(
        &self,
        photo_path: Option<&str>,
        video_path: Option<&str>,
        video_start_ts: Option<f64>,
        fallback: bool,
    ) -> GramResult<Option<PhotoInfo>> {
        let file = match photo_path {
            Some(p) => Some(
                self.upload_via_pool(Path::new(p), None, None, None)
                    .await?
                    .input_file,
            ),
            None => None,
        };
        let video = match video_path {
            Some(v) => Some(
                self.upload_via_pool(Path::new(v), None, None, None)
                    .await?
                    .input_file,
            ),
            None => None,
        };
        if file.is_none() && video.is_none() {
            return Err(GramError::InvalidArgument(
                "either photo_path or video_path must be provided".to_string(),
            ));
        }
        let res = self
            .invoke_typed(&functions::photos::UploadProfilePhoto {
                fallback,
                bot: None,
                file,
                video,
                video_start_ts,
                video_emoji_markup: None,
            })
            .await?;
        let enums::photos::Photo::Photo(pp) = res;
        self.cache_users_and_chats(&pp.users, &[]).await;
        Ok(photo_from_tl(&pp.photo))
    }

    /// Deletes one or more profile photos by `(id, access_hash, file_reference)`.
    pub async fn delete_profile_photos(
        &self,
        photos: Vec<(i64, i64, Vec<u8>)>,
    ) -> GramResult<Vec<i64>> {
        let id = photos
            .into_iter()
            .map(|(id, access_hash, file_reference)| {
                enums::InputPhoto::InputPhoto(Box::new(types::InputPhoto {
                    id,
                    access_hash,
                    file_reference,
                }))
            })
            .collect();
        self.invoke_typed(&functions::photos::DeletePhotos { id })
            .await
    }

    /// Retrieves a user's profile photos.
    pub async fn get_chat_photos(
        &self,
        user: &PeerRef,
        offset: i32,
        limit: i32,
    ) -> GramResult<Vec<PhotoInfo>> {
        let user_id = self.resolve_input_user(user).await?;
        let res = self
            .invoke_typed(&functions::photos::GetUserPhotos {
                user_id,
                offset,
                max_id: 0,
                limit: limit.clamp(1, 100),
            })
            .await?;
        match res {
            enums::photos::Photos::Photos(p) => {
                self.cache_users_and_chats(&p.users, &[]).await;
                Ok(p.photos.iter().filter_map(photo_from_tl).collect())
            }
            enums::photos::Photos::PhotosSlice(p) => {
                self.cache_users_and_chats(&p.users, &[]).await;
                Ok(p.photos.iter().filter_map(photo_from_tl).collect())
            }
        }
    }

    /// Fetches Telegram's remote `help.getAppConfig` JSON object as a serialized JSON string.
    pub async fn get_app_config(&self) -> GramResult<String> {
        let res = self
            .invoke_typed(&functions::help::GetAppConfig { hash: 0 })
            .await?;
        match res {
            enums::help::AppConfig::AppConfig(cfg) => Ok(json_value_to_string(&cfg.config)),
            enums::help::AppConfig::AppConfigNotModified => Ok("{}".to_string()),
        }
    }
}

fn build_new_password_kdf(
    algo: &enums::PasswordKdfAlgo,
    new_password: &str,
) -> GramResult<(enums::PasswordKdfAlgo, Vec<u8>)> {
    match algo {
        enums::PasswordKdfAlgo::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow(
            kdf,
        ) => {
            let mut extra_salt = [0u8; 32];
            rand::rng().fill_bytes(&mut extra_salt);
            let mut salt1 = kdf.salt1.clone();
            salt1.extend_from_slice(&extra_salt);

            let h1 = sha256_multi(&[&salt1, new_password.as_bytes(), &salt1]);
            let h2 = sha256_multi(&[&kdf.salt2, &h1, &kdf.salt2]);
            let pbkdf = pbkdf2_hmac_sha512(&h2, &salt1, 100_000);
            let x_bytes = sha256_multi(&[&kdf.salt2, &pbkdf, &kdf.salt2]);

            let x = BigUint::from_bytes_be(&x_bytes);
            let g = BigUint::from(kdf.g as u32);
            let p = BigUint::from_bytes_be(&kdf.p);
            let v = g.modpow(&x, &p);
            let v_bytes = biguint_to_256_be(&v);

            let updated_algo =
                enums::PasswordKdfAlgo::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow(
                    Box::new(
                        types::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow {
                            salt1,
                            salt2: kdf.salt2.clone(),
                            g: kdf.g,
                            p: kdf.p.clone(),
                        },
                    ),
                );
            Ok((updated_algo, v_bytes))
        }
        enums::PasswordKdfAlgo::PasswordKdfAlgoUnknown => Err(GramError::Protocol(
            "Telegram returned unknown PasswordKdfAlgo".to_string(),
        )),
    }
}
