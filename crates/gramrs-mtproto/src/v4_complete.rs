use std::path::Path;

use gramrs_tl::{enums, functions, types};
use rand::RngExt;

use crate::client::TelegramClient;
use crate::errors::{GramError, GramResult};
use crate::file_id::decode_file_id;
use crate::formatting::parse_text;
use crate::media::{self, MediaInfo};
use crate::session::b64url_decode;
use crate::types::{
    ChatInviteImporterInfo, GlobalPrivacySettingsInfo, IncomingMessage, InviteLinkInfo,
    PaymentFormInfo, PeerRef, PrivacyRuleInfo, ReplyMarkupInput, StarGiftCollectionInfo,
    StickerSetInfo, StoryViewInfo, UploadedFileInfo, UserInfo,
};

fn decode_inline_message_id(inline_message_id: &str) -> GramResult<enums::InputBotInlineMessageID> {
    let raw = b64url_decode(inline_message_id.trim())
        .map_err(|e| GramError::InvalidArgument(format!("invalid inline_message_id: {e}")))?;
    match raw.len() {
        20 => {
            let dc_id = i32::from_le_bytes(raw[0..4].try_into().unwrap());
            let id = i64::from_le_bytes(raw[4..12].try_into().unwrap());
            let access_hash = i64::from_le_bytes(raw[12..20].try_into().unwrap());
            Ok(enums::InputBotInlineMessageID::InputBotInlineMessageID(
                Box::new(types::InputBotInlineMessageID {
                    dc_id,
                    id,
                    access_hash,
                }),
            ))
        }
        24 => {
            let dc_id = i32::from_le_bytes(raw[0..4].try_into().unwrap());
            let owner_id = i64::from_le_bytes(raw[4..12].try_into().unwrap());
            let id = i32::from_le_bytes(raw[12..16].try_into().unwrap());
            let access_hash = i64::from_le_bytes(raw[16..24].try_into().unwrap());
            Ok(enums::InputBotInlineMessageID::InputBotInlineMessageID64(
                Box::new(types::InputBotInlineMessageID64 {
                    dc_id,
                    owner_id,
                    id,
                    access_hash,
                }),
            ))
        }
        n => Err(GramError::InvalidArgument(format!(
            "unrecognized inline_message_id length ({n} bytes; expected 20 or 24)"
        ))),
    }
}

fn privacy_key_from_str(key: &str) -> GramResult<enums::InputPrivacyKey> {
    match key.trim().to_ascii_lowercase().as_str() {
        "status" | "status_timestamp" | "last_seen" => {
            Ok(enums::InputPrivacyKey::InputPrivacyKeyStatusTimestamp)
        }
        "chat_invite" | "groups" => Ok(enums::InputPrivacyKey::InputPrivacyKeyChatInvite),
        "phone_call" | "calls" => Ok(enums::InputPrivacyKey::InputPrivacyKeyPhoneCall),
        "phone_p2p" | "p2p" => Ok(enums::InputPrivacyKey::InputPrivacyKeyPhoneP2P),
        "forwards" => Ok(enums::InputPrivacyKey::InputPrivacyKeyForwards),
        "profile_photo" | "photo" => Ok(enums::InputPrivacyKey::InputPrivacyKeyProfilePhoto),
        "phone_number" | "phone" => Ok(enums::InputPrivacyKey::InputPrivacyKeyPhoneNumber),
        "added_by_phone" => Ok(enums::InputPrivacyKey::InputPrivacyKeyAddedByPhone),
        "voice_messages" | "voice" => Ok(enums::InputPrivacyKey::InputPrivacyKeyVoiceMessages),
        "about" | "bio" => Ok(enums::InputPrivacyKey::InputPrivacyKeyAbout),
        "birthday" => Ok(enums::InputPrivacyKey::InputPrivacyKeyBirthday),
        "star_gifts_auto_save" | "gifts" => {
            Ok(enums::InputPrivacyKey::InputPrivacyKeyStarGiftsAutoSave)
        }
        "no_paid_messages" => Ok(enums::InputPrivacyKey::InputPrivacyKeyNoPaidMessages),
        "saved_music" => Ok(enums::InputPrivacyKey::InputPrivacyKeySavedMusic),
        other => Err(GramError::InvalidArgument(format!(
            "unknown privacy key '{other}'"
        ))),
    }
}

fn privacy_rule_to_info(r: &enums::PrivacyRule) -> PrivacyRuleInfo {
    match r {
        enums::PrivacyRule::PrivacyValueAllowContacts => PrivacyRuleInfo {
            kind: "allow_contacts".to_string(),
            ..Default::default()
        },
        enums::PrivacyRule::PrivacyValueAllowAll => PrivacyRuleInfo {
            kind: "allow_all".to_string(),
            ..Default::default()
        },
        enums::PrivacyRule::PrivacyValueAllowUsers(u) => PrivacyRuleInfo {
            kind: "allow_users".to_string(),
            users: u.users.clone(),
            chats: Vec::new(),
        },
        enums::PrivacyRule::PrivacyValueDisallowContacts => PrivacyRuleInfo {
            kind: "disallow_contacts".to_string(),
            ..Default::default()
        },
        enums::PrivacyRule::PrivacyValueDisallowAll => PrivacyRuleInfo {
            kind: "disallow_all".to_string(),
            ..Default::default()
        },
        enums::PrivacyRule::PrivacyValueDisallowUsers(u) => PrivacyRuleInfo {
            kind: "disallow_users".to_string(),
            users: u.users.clone(),
            chats: Vec::new(),
        },
        enums::PrivacyRule::PrivacyValueAllowChatParticipants(c) => PrivacyRuleInfo {
            kind: "allow_chats".to_string(),
            users: Vec::new(),
            chats: c.chats.clone(),
        },
        enums::PrivacyRule::PrivacyValueDisallowChatParticipants(c) => PrivacyRuleInfo {
            kind: "disallow_chats".to_string(),
            users: Vec::new(),
            chats: c.chats.clone(),
        },
        enums::PrivacyRule::PrivacyValueAllowCloseFriends => PrivacyRuleInfo {
            kind: "allow_close_friends".to_string(),
            ..Default::default()
        },
        enums::PrivacyRule::PrivacyValueAllowPremium => PrivacyRuleInfo {
            kind: "allow_premium".to_string(),
            ..Default::default()
        },
        enums::PrivacyRule::PrivacyValueAllowBots => PrivacyRuleInfo {
            kind: "allow_bots".to_string(),
            ..Default::default()
        },
        enums::PrivacyRule::PrivacyValueDisallowBots => PrivacyRuleInfo {
            kind: "disallow_bots".to_string(),
            ..Default::default()
        },
    }
}

fn exported_invite_to_info(inv: &enums::ExportedChatInvite) -> Option<InviteLinkInfo> {
    match inv {
        enums::ExportedChatInvite::ChatInviteExported(i) => Some(InviteLinkInfo {
            invite_link: i.link.clone(),
            title: i.title.clone(),
            expire_date: i.expire_date,
            usage_limit: i.usage_limit,
            usage: i.usage,
            creates_join_request: i.request_needed,
            is_revoked: i.revoked,
            is_primary: i.permanent,
        }),
        enums::ExportedChatInvite::ChatInvitePublicJoinRequests => None,
    }
}

fn doc_to_media_v4(doc: &enums::Document) -> Option<MediaInfo> {
    match doc {
        enums::Document::Document(d) => Some(MediaInfo {
            kind: "sticker".to_string(),
            id: d.id,
            access_hash: d.access_hash,
            file_reference: d.file_reference.clone(),
            dc_id: d.dc_id,
            file_name: None,
            mime_type: Some(d.mime_type.clone()),
            size: d.size,
            thumb_size: String::new(),
            width: None,
            height: None,
            duration: None,
            title: None,
            performer: None,
            origin_chat_id: None,
            origin_message_id: None,
        }),
        enums::Document::DocumentEmpty(_) => None,
    }
}

fn sticker_set_to_info_v4(set: &enums::StickerSet, docs: &[enums::Document]) -> StickerSetInfo {
    let enums::StickerSet::StickerSet(s) = set;
    StickerSetInfo {
        id: s.id,
        access_hash: s.access_hash,
        title: s.title.clone(),
        short_name: s.short_name.clone(),
        count: s.count,
        official: s.official,
        masks: s.masks,
        emojis: s.emojis,
        archived: s.archived,
        stickers: docs.iter().filter_map(doc_to_media_v4).collect(),
    }
}

impl TelegramClient {
    async fn resolve_media_source_to_input_media(
        &self,
        source: &str,
        spoiler: bool,
    ) -> GramResult<enums::InputMedia> {
        if Path::new(source).exists() {
            let path = Path::new(source);
            let uploaded = self.upload_via_pool(path, None, None, None).await?;
            let mime = media::guess_mime_type(&uploaded.file_name);
            if mime.starts_with("image/") && mime != "image/webp" {
                Ok(enums::InputMedia::InputMediaUploadedPhoto(Box::new(
                    types::InputMediaUploadedPhoto {
                        spoiler,
                        live_photo: false,
                        file: uploaded.input_file,
                        stickers: None,
                        ttl_seconds: None,
                        video: None,
                    },
                )))
            } else {
                Ok(enums::InputMedia::InputMediaUploadedDocument(Box::new(
                    types::InputMediaUploadedDocument {
                        nosound_video: false,
                        force_file: false,
                        spoiler,
                        file: uploaded.input_file,
                        thumb: None,
                        mime_type: mime.to_string(),
                        attributes: vec![enums::DocumentAttribute::DocumentAttributeFilename(
                            Box::new(types::DocumentAttributeFilename {
                                file_name: uploaded.file_name,
                            }),
                        )],
                        stickers: None,
                        video_cover: None,
                        video_timestamp: None,
                        ttl_seconds: None,
                    },
                )))
            }
        } else {
            Ok(decode_file_id(source)?.to_input_media(spoiler))
        }
    }

    // =========================================================================
    // 1. Messages & Inline Edits + Specialized Send Methods
    // =========================================================================

    /// Edits the caption of a media message.
    pub async fn edit_message_caption(
        &self,
        chat: &PeerRef,
        message_id: i32,
        caption: &str,
        parse_mode: Option<String>,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let eff_pm = self.effective_parse_mode(parse_mode.as_deref());
        let (plain, ents) = parse_text(caption, eff_pm.as_deref()).map_err(GramError::InvalidArgument)?;
        let updates = self
            .invoke_typed(&functions::messages::EditMessage {
                no_webpage: false,
                invert_media: false,
                peer,
                id: message_id,
                message: Some(plain),
                media: None,
                reply_markup: reply_markup.map(|m| m.into_tl()),
                entities: ents,
                schedule_date: None,
                schedule_repeat_period: None,
                quick_reply_shortcut_id: None,
                rich_message: None,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Replaces the media (and optional caption/markup) of an existing message.
    #[allow(clippy::too_many_arguments)]
    pub async fn edit_message_media(
        &self,
        chat: &PeerRef,
        message_id: i32,
        media_source: &str,
        caption: Option<String>,
        parse_mode: Option<String>,
        spoiler: bool,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let tl_media = self
            .resolve_media_source_to_input_media(media_source, spoiler)
            .await?;
        let eff_pm = self.effective_parse_mode(parse_mode.as_deref());
        let (msg_text, ents) = match caption {
            Some(c) => {
                let (plain, e) = parse_text(&c, eff_pm.as_deref()).map_err(GramError::InvalidArgument)?;
                (Some(plain), e)
            }
            None => (None, None),
        };
        let updates = self
            .invoke_typed(&functions::messages::EditMessage {
                no_webpage: false,
                invert_media: false,
                peer,
                id: message_id,
                message: msg_text,
                media: Some(tl_media),
                reply_markup: reply_markup.map(|m| m.into_tl()),
                entities: ents,
                schedule_date: None,
                schedule_repeat_period: None,
                quick_reply_shortcut_id: None,
                rich_message: None,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }


    /// Edits the text of an inline bot message identified by `inline_message_id`.
    pub async fn edit_inline_text_str(
        &self,
        inline_message_id: &str,
        text: &str,
        parse_mode: Option<String>,
        no_webpage: bool,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<bool> {
        let id = decode_inline_message_id(inline_message_id)?;
        let eff_pm = self.effective_parse_mode(parse_mode.as_deref());
        let (plain, ents) = parse_text(text, eff_pm.as_deref()).map_err(GramError::InvalidArgument)?;
        self.invoke_typed(&functions::messages::EditInlineBotMessage {
            no_webpage,
            invert_media: false,
            id,
            message: Some(plain),
            media: None,
            reply_markup: reply_markup.map(|m| m.into_tl()),
            entities: ents,
            rich_message: None,
        })
        .await
    }

    /// Edits the caption of an inline bot media message.
    pub async fn edit_inline_caption(
        &self,
        inline_message_id: &str,
        caption: &str,
        parse_mode: Option<String>,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<bool> {
        self.edit_inline_text_str(inline_message_id, caption, parse_mode, false, reply_markup)
            .await
    }

    /// Replaces the media of an inline bot message.
    pub async fn edit_inline_media(
        &self,
        inline_message_id: &str,
        media_source: &str,
        caption: Option<String>,
        parse_mode: Option<String>,
        spoiler: bool,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<bool> {
        let id = decode_inline_message_id(inline_message_id)?;
        let tl_media = self
            .resolve_media_source_to_input_media(media_source, spoiler)
            .await?;
        let eff_pm = self.effective_parse_mode(parse_mode.as_deref());
        let (msg_text, ents) = match caption {
            Some(c) => {
                let (plain, e) = parse_text(&c, eff_pm.as_deref()).map_err(GramError::InvalidArgument)?;
                (Some(plain), e)
            }
            None => (None, None),
        };
        self.invoke_typed(&functions::messages::EditInlineBotMessage {
            no_webpage: false,
            invert_media: false,
            id,
            message: msg_text,
            media: Some(tl_media),
            reply_markup: reply_markup.map(|m| m.into_tl()),
            entities: ents,
            rich_message: None,
        })
        .await
    }

    /// Edits only the inline keyboard of an inline bot message.
    pub async fn edit_inline_reply_markup(
        &self,
        inline_message_id: &str,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<bool> {
        let id = decode_inline_message_id(inline_message_id)?;
        self.invoke_typed(&functions::messages::EditInlineBotMessage {
            no_webpage: false,
            invert_media: false,
            id,
            message: None,
            media: None,
            reply_markup: reply_markup.map(|m| m.into_tl()),
            entities: None,
            rich_message: None,
        })
        .await
    }

    /// Copies an entire media group (album) from `from_chat` to `to_chat` without forward header.
    pub async fn copy_media_group(
        &self,
        to_chat: &PeerRef,
        from_chat: &PeerRef,
        message_id: i32,
        captions: Option<Vec<String>>,
        silent: bool,
    ) -> GramResult<Vec<i32>> {
        let group: Vec<IncomingMessage> = self.get_media_group(from_chat, message_id).await?;
        let mut items = Vec::with_capacity(group.len());
        for (idx, m) in group.iter().enumerate() {
            if let Some(ref media) = m.media {
                let cap = captions
                    .as_ref()
                    .and_then(|v| v.get(idx).cloned())
                    .or_else(|| {
                        if m.text.is_empty() {
                            None
                        } else {
                            Some(m.text.clone())
                        }
                    });
                items.push(crate::types::InputAlbumItem {
                    kind: media.kind.clone(),
                    source: media.file_id(),
                    caption: cap,
                    parse_mode: None,
                });
            }
        }
        self.send_media_group(to_chat, items, None, None, silent)
            .await
    }


    /// Sends Telegram Stars Paid Media (`inputMediaPaidMedia`).
    #[allow(clippy::too_many_arguments)]
    pub async fn send_paid_media(
        &self,
        chat: &PeerRef,
        stars_amount: i64,
        media_sources: Vec<String>,
        caption: Option<String>,
        parse_mode: Option<String>,
        payload: Option<String>,
        reply_to_message_id: Option<i32>,
        silent: bool,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let mut extended_media = Vec::with_capacity(media_sources.len());
        for src in &media_sources {
            extended_media.push(self.resolve_media_source_to_input_media(src, false).await?);
        }
        let media = enums::InputMedia::InputMediaPaidMedia(Box::new(types::InputMediaPaidMedia {
            stars_amount,
            extended_media,
            payload,
        }));
        self.send_raw_input_media(
            peer,
            media,
            caption,
            parse_mode,
            reply_to_message_id,
            None,
            silent,
        )
        .await
    }

    /// Sends a Telegram Payment / Stars Invoice (`inputMediaInvoice`).
    #[allow(clippy::too_many_arguments)]
    pub async fn send_invoice(
        &self,
        chat: &PeerRef,
        title: &str,
        description: &str,
        payload: Vec<u8>,
        currency: &str,
        prices: Vec<(String, i64)>,
        provider_token: Option<String>,
        start_parameter: Option<String>,
        reply_to_message_id: Option<i32>,
        reply_markup: Option<ReplyMarkupInput>,
        silent: bool,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let tl_prices = prices
            .into_iter()
            .map(|(label, amount)| {
                enums::LabeledPrice::LabeledPrice(Box::new(types::LabeledPrice { label, amount }))
            })
            .collect();
        let invoice = enums::Invoice::Invoice(Box::new(types::Invoice {
            test: false,
            name_requested: false,
            phone_requested: false,
            email_requested: false,
            shipping_address_requested: false,
            flexible: false,
            phone_to_provider: false,
            email_to_provider: false,
            recurring: false,
            currency: currency.to_string(),
            prices: tl_prices,
            max_tip_amount: None,
            suggested_tip_amounts: None,
            terms_url: None,
            subscription_period: None,
        }));
        let media = enums::InputMedia::InputMediaInvoice(Box::new(types::InputMediaInvoice {
            title: title.to_string(),
            description: description.to_string(),
            photo: None,
            invoice,
            payload,
            provider: provider_token,
            provider_data: enums::DataJSON::DataJSON(Box::new(types::DataJSON {
                data: "{}".to_string(),
            })),
            start_param: start_parameter,
            extended_media: None,
        }));
        self.send_raw_input_media(
            peer,
            media,
            None,
            None,
            reply_to_message_id,
            reply_markup,
            silent,
        )
        .await
    }

    /// Sends a Layer 222 Interactive Checklist (`inputMediaTodo`).
    #[allow(clippy::too_many_arguments)]
    pub async fn send_checklist(
        &self,
        chat: &PeerRef,
        title: &str,
        tasks: Vec<String>,
        others_can_add_tasks: bool,
        others_can_mark_tasks_as_done: bool,
        reply_to_message_id: Option<i32>,
        silent: bool,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let list = tasks
            .into_iter()
            .enumerate()
            .map(|(idx, text)| {
                enums::TodoItem::TodoItem(Box::new(types::TodoItem {
                    id: (idx as i32) + 1,
                    title: enums::TextWithEntities::TextWithEntities(Box::new(
                        types::TextWithEntities {
                            text,
                            entities: Vec::new(),
                        },
                    )),
                }))
            })
            .collect();
        let media = enums::InputMedia::InputMediaTodo(Box::new(types::InputMediaTodo {
            todo: enums::TodoList::TodoList(Box::new(types::TodoList {
                others_can_append: others_can_add_tasks,
                others_can_complete: others_can_mark_tasks_as_done,
                title: enums::TextWithEntities::TextWithEntities(Box::new(
                    types::TextWithEntities {
                        text: title.to_string(),
                        entities: Vec::new(),
                    },
                )),
                list,
            })),
        }));
        self.send_raw_input_media(peer, media, None, None, reply_to_message_id, None, silent)
            .await
    }


    /// Sends a Bot API HTML5 game (`inputMediaGame`).
    pub async fn send_game(
        &self,
        chat: &PeerRef,
        game_short_name: &str,
        reply_to_message_id: Option<i32>,
        reply_markup: Option<ReplyMarkupInput>,
        silent: bool,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let media = enums::InputMedia::InputMediaGame(Box::new(types::InputMediaGame {
            id: enums::InputGame::InputGameShortName(Box::new(types::InputGameShortName {
                bot_id: enums::InputUser::InputUserSelf,
                short_name: game_short_name.to_string(),
            })),
        }));
        self.send_raw_input_media(
            peer,
            media,
            None,
            None,
            reply_to_message_id,
            reply_markup,
            silent,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn send_raw_input_media(
        &self,
        peer: enums::InputPeer,
        media: enums::InputMedia,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_to_message_id: Option<i32>,
        reply_markup: Option<ReplyMarkupInput>,
        silent: bool,
    ) -> GramResult<i32> {
        let eff_pm = self.effective_parse_mode(parse_mode.as_deref());
        let (msg_text, ents) = match caption {
            Some(c) => {
                let (plain, e) = parse_text(&c, eff_pm.as_deref()).map_err(GramError::InvalidArgument)?;
                (plain, e)
            }
            None => (String::new(), None),
        };
        let reply_to = reply_to_message_id.map(|rid| {
            enums::InputReplyTo::InputReplyToMessage(Box::new(types::InputReplyToMessage {
                reply_to_msg_id: rid,
                top_msg_id: None,
                reply_to_peer_id: None,
                quote_text: None,
                quote_entities: None,
                quote_offset: None,
                monoforum_peer_id: None,
                todo_item_id: None,
                poll_option: None,
                quote_rich: None,
            }))
        });
        let random_id: i64 = rand::rng().random();
        let updates = self
            .invoke_typed(&functions::messages::SendMedia {
                silent,
                background: false,
                clear_draft: false,
                noforwards: false,
                update_stickersets_order: false,
                invert_media: false,
                allow_paid_floodskip: false,
                peer,
                reply_to,
                media,
                message: msg_text,
                random_id,
                reply_markup: reply_markup.map(|m| m.into_tl()),
                entities: ents,
                schedule_date: None,
                schedule_repeat_period: None,
                send_as: None,
                quick_reply_shortcut: None,
                effect: None,
                allow_paid_stars: None,
                suggested_post: None,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        if let enums::Updates::Updates(u) = &updates {
            for upd in &u.updates {
                if let enums::Update::UpdateMessageID(id) = upd {
                    return Ok(id.id);
                }
            }
        }
        Ok(0)
    }

    // =========================================================================
    // 2. Chats & Invite Links
    // =========================================================================

    /// Sets a new chat photo or video for a group, supergroup, or channel.
    pub async fn set_chat_photo(
        &self,
        chat: &PeerRef,
        photo_path: Option<&str>,
        video_path: Option<&str>,
        video_start_ts: Option<f64>,
    ) -> GramResult<bool> {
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
        let photo = enums::InputChatPhoto::InputChatUploadedPhoto(Box::new(
            types::InputChatUploadedPhoto {
                file,
                video,
                video_start_ts,
                video_emoji_markup: None,
            },
        ));
        let peer = self.resolve_peer_ref(chat).await?;
        let updates = match peer {
            enums::InputPeer::InputPeerChannel(ch) => {
                self.invoke_typed(&functions::channels::EditPhoto {
                    channel: enums::InputChannel::InputChannel(Box::new(types::InputChannel {
                        channel_id: ch.channel_id,
                        access_hash: ch.access_hash,
                    })),
                    photo,
                })
                .await?
            }
            enums::InputPeer::InputPeerChat(c) => {
                self.invoke_typed(&functions::messages::EditChatPhoto {
                    chat_id: c.chat_id,
                    photo,
                })
                .await?
            }
            _ => {
                return Err(GramError::InvalidArgument(
                    "set_chat_photo requires a group, supergroup, or channel".to_string(),
                ));
            }
        };
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Deletes the profile photo of a group, supergroup, or channel.
    pub async fn delete_chat_photo(&self, chat: &PeerRef) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let updates = match peer {
            enums::InputPeer::InputPeerChannel(ch) => {
                self.invoke_typed(&functions::channels::EditPhoto {
                    channel: enums::InputChannel::InputChannel(Box::new(types::InputChannel {
                        channel_id: ch.channel_id,
                        access_hash: ch.access_hash,
                    })),
                    photo: enums::InputChatPhoto::InputChatPhotoEmpty,
                })
                .await?
            }
            enums::InputPeer::InputPeerChat(c) => {
                self.invoke_typed(&functions::messages::EditChatPhoto {
                    chat_id: c.chat_id,
                    photo: enums::InputChatPhoto::InputChatPhotoEmpty,
                })
                .await?
            }
            _ => {
                return Err(GramError::InvalidArgument(
                    "delete_chat_photo requires a group, supergroup, or channel".to_string(),
                ));
            }
        };
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Returns the member count of a group, supergroup, or channel.
    pub async fn get_chat_members_count(&self, chat: &PeerRef) -> GramResult<i32> {
        let info = self.get_chat(chat).await?;
        Ok(info.members_count.unwrap_or(0))
    }

    /// Returns the total number of dialogs (chats) in the current account.
    pub async fn get_dialogs_count(&self, folder_id: Option<i32>) -> GramResult<i32> {
        let res = self
            .invoke_typed(&functions::messages::GetDialogs {
                exclude_pinned: false,
                folder_id,
                offset_date: 0,
                offset_id: 0,
                offset_peer: enums::InputPeer::InputPeerEmpty,
                limit: 1,
                hash: 0,
            })
            .await?;
        Ok(match res {
            enums::messages::Dialogs::Dialogs(d) => d.dialogs.len() as i32,
            enums::messages::Dialogs::DialogsSlice(d) => d.count,
            enums::messages::Dialogs::DialogsNotModified(d) => d.count,
        })
    }

    /// Returns the total number of messages in `chat`'s history.
    pub async fn get_chat_history_count(&self, chat: &PeerRef) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::GetHistory {
                peer,
                offset_id: 0,
                offset_date: 0,
                add_offset: 0,
                limit: 1,
                max_id: 0,
                min_id: 0,
                hash: 0,
            })
            .await?;
        Ok(match res {
            enums::messages::Messages::Messages(m) => m.messages.len() as i32,
            enums::messages::Messages::MessagesSlice(m) => m.count,
            enums::messages::Messages::ChannelMessages(m) => m.count,
            enums::messages::Messages::MessagesNotModified(m) => m.count,
        })
    }

    /// Fetches metadata for a specific exported chat invite link.
    pub async fn get_chat_invite_link(
        &self,
        chat: &PeerRef,
        invite_link: &str,
    ) -> GramResult<Option<InviteLinkInfo>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::GetExportedChatInvite {
                peer,
                link: invite_link.to_string(),
            })
            .await?;
        match res {
            enums::messages::ExportedChatInvite::ExportedChatInvite(e) => {
                self.cache_users_and_chats(&e.users, &[]).await;
                Ok(exported_invite_to_info(&e.invite))
            }
            enums::messages::ExportedChatInvite::ExportedChatInviteReplaced(e) => {
                self.cache_users_and_chats(&e.users, &[]).await;
                Ok(exported_invite_to_info(&e.new_invite))
            }
        }
    }

    /// Edits an existing chat invite link's title, expiration, usage limit, or approval flag.
    #[allow(clippy::too_many_arguments)]
    pub async fn edit_chat_invite_link(
        &self,
        chat: &PeerRef,
        invite_link: &str,
        title: Option<String>,
        expire_date: Option<i32>,
        usage_limit: Option<i32>,
        request_needed: Option<bool>,
    ) -> GramResult<Option<InviteLinkInfo>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::EditExportedChatInvite {
                revoked: false,
                peer,
                link: invite_link.to_string(),
                expire_date,
                usage_limit,
                request_needed,
                title,
            })
            .await?;
        match res {
            enums::messages::ExportedChatInvite::ExportedChatInvite(e) => {
                self.cache_users_and_chats(&e.users, &[]).await;
                Ok(exported_invite_to_info(&e.invite))
            }
            enums::messages::ExportedChatInvite::ExportedChatInviteReplaced(e) => {
                self.cache_users_and_chats(&e.users, &[]).await;
                Ok(exported_invite_to_info(&e.new_invite))
            }
        }
    }

    /// Permanently deletes a revoked chat invite link.
    pub async fn delete_chat_invite_link(
        &self,
        chat: &PeerRef,
        invite_link: &str,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        self.invoke_typed(&functions::messages::DeleteExportedChatInvite {
            peer,
            link: invite_link.to_string(),
        })
        .await
    }

    /// Lists chat invite links created by `admin` (default `"me"`).
    pub async fn get_chat_admin_invite_links(
        &self,
        chat: &PeerRef,
        admin: Option<&PeerRef>,
        revoked: bool,
        limit: i32,
    ) -> GramResult<Vec<InviteLinkInfo>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let admin_id = match admin {
            Some(a) => self.resolve_input_user(a).await?,
            None => enums::InputUser::InputUserSelf,
        };
        let res = self
            .invoke_typed(&functions::messages::GetExportedChatInvites {
                revoked,
                peer,
                admin_id,
                offset_date: None,
                offset_link: None,
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::messages::ExportedChatInvites::ExportedChatInvites(e) = res;
        self.cache_users_and_chats(&e.users, &[]).await;
        Ok(e.invites
            .iter()
            .filter_map(exported_invite_to_info)
            .collect())
    }

    /// Lists pending join requests (or invite link joiners) for `chat`.
    pub async fn get_chat_join_requests(
        &self,
        chat: &PeerRef,
        invite_link: Option<String>,
        query: Option<String>,
        limit: i32,
    ) -> GramResult<Vec<ChatInviteImporterInfo>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::GetChatInviteImporters {
                requested: true,
                subscription_expired: false,
                peer,
                link: invite_link,
                q: query,
                offset_date: 0,
                offset_user: enums::InputUser::InputUserEmpty,
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::messages::ChatInviteImporters::ChatInviteImporters(ci) = res;
        self.cache_users_and_chats(&ci.users, &[]).await;
        Ok(ci
            .importers
            .into_iter()
            .map(|imp| {
                let enums::ChatInviteImporter::ChatInviteImporter(x) = imp;
                ChatInviteImporterInfo {
                    user_id: x.user_id,
                    date: x.date,
                    requested: x.requested,
                    via_chatlist: x.via_chatlist,
                    about: x.about,
                    approved_by: x.approved_by,
                }
            })
            .collect())
    }

    // =========================================================================
    // 3. Account Privacy, Global Privacy, Contacts & Utilities
    // =========================================================================

    /// Retrieves privacy rules for a given key (e.g. `"status"`, `"phone_number"`, `"chat_invite"`).
    pub async fn get_privacy(&self, key: &str) -> GramResult<Vec<PrivacyRuleInfo>> {
        let tl_key = privacy_key_from_str(key)?;
        let res = self
            .invoke_typed(&functions::account::GetPrivacy { key: tl_key })
            .await?;
        let enums::account::PrivacyRules::PrivacyRules(pr) = res;
        self.cache_users_and_chats(&pr.users, &pr.chats).await;
        Ok(pr.rules.iter().map(privacy_rule_to_info).collect())
    }

    /// Updates privacy rules for a given key (`allow`: `"all"`, `"contacts"`, `"nobody"`, `"close_friends"`).
    pub async fn set_privacy(
        &self,
        key: &str,
        allow: &str,
        allow_users: Vec<PeerRef>,
        disallow_users: Vec<PeerRef>,
    ) -> GramResult<Vec<PrivacyRuleInfo>> {
        let tl_key = privacy_key_from_str(key)?;
        let mut rules = Vec::new();
        if !allow_users.is_empty() {
            let mut u = Vec::with_capacity(allow_users.len());
            for p in &allow_users {
                u.push(self.resolve_input_user(p).await?);
            }
            rules.push(enums::InputPrivacyRule::InputPrivacyValueAllowUsers(
                Box::new(types::InputPrivacyValueAllowUsers { users: u }),
            ));
        }
        if !disallow_users.is_empty() {
            let mut u = Vec::with_capacity(disallow_users.len());
            for p in &disallow_users {
                u.push(self.resolve_input_user(p).await?);
            }
            rules.push(enums::InputPrivacyRule::InputPrivacyValueDisallowUsers(
                Box::new(types::InputPrivacyValueDisallowUsers { users: u }),
            ));
        }
        match allow.trim().to_ascii_lowercase().as_str() {
            "all" | "everybody" | "public" => {
                rules.push(enums::InputPrivacyRule::InputPrivacyValueAllowAll)
            }
            "contacts" => rules.push(enums::InputPrivacyRule::InputPrivacyValueAllowContacts),
            "close_friends" => {
                rules.push(enums::InputPrivacyRule::InputPrivacyValueAllowCloseFriends)
            }
            _ => rules.push(enums::InputPrivacyRule::InputPrivacyValueDisallowAll),
        }
        let res = self
            .invoke_typed(&functions::account::SetPrivacy { key: tl_key, rules })
            .await?;
        let enums::account::PrivacyRules::PrivacyRules(pr) = res;
        self.cache_users_and_chats(&pr.users, &pr.chats).await;
        Ok(pr.rules.iter().map(privacy_rule_to_info).collect())
    }

    /// Retrieves global account privacy settings.
    pub async fn get_global_privacy_settings(&self) -> GramResult<GlobalPrivacySettingsInfo> {
        let res = self
            .invoke_typed(&functions::account::GetGlobalPrivacySettings {})
            .await?;
        let enums::GlobalPrivacySettings::GlobalPrivacySettings(s) = res;
        Ok(GlobalPrivacySettingsInfo {
            archive_and_mute_new_noncontact_peers: s.archive_and_mute_new_noncontact_peers,
            keep_archived_unmuted: s.keep_archived_unmuted,
            keep_archived_folders: s.keep_archived_folders,
            hide_read_marks: s.hide_read_marks,
            new_noncontact_peers_require_premium: s.new_noncontact_peers_require_premium,
            display_gifts_button: s.display_gifts_button,
            noncontact_peers_paid_stars: s.noncontact_peers_paid_stars,
        })
    }

    /// Updates global account privacy settings.
    #[allow(clippy::too_many_arguments)]
    pub async fn set_global_privacy_settings(
        &self,
        archive_and_mute_new_noncontact_peers: bool,
        keep_archived_unmuted: bool,
        keep_archived_folders: bool,
        hide_read_marks: bool,
        new_noncontact_peers_require_premium: bool,
        display_gifts_button: bool,
        noncontact_peers_paid_stars: Option<i64>,
    ) -> GramResult<GlobalPrivacySettingsInfo> {
        let res = self
            .invoke_typed(&functions::account::SetGlobalPrivacySettings {
                settings: enums::GlobalPrivacySettings::GlobalPrivacySettings(Box::new(
                    types::GlobalPrivacySettings {
                        archive_and_mute_new_noncontact_peers,
                        keep_archived_unmuted,
                        keep_archived_folders,
                        hide_read_marks,
                        new_noncontact_peers_require_premium,
                        display_gifts_button,
                        noncontact_peers_paid_stars,
                        disallowed_gifts: None,
                    },
                )),
            })
            .await?;
        let enums::GlobalPrivacySettings::GlobalPrivacySettings(s) = res;
        Ok(GlobalPrivacySettingsInfo {
            archive_and_mute_new_noncontact_peers: s.archive_and_mute_new_noncontact_peers,
            keep_archived_unmuted: s.keep_archived_unmuted,
            keep_archived_folders: s.keep_archived_folders,
            hide_read_marks: s.hide_read_marks,
            new_noncontact_peers_require_premium: s.new_noncontact_peers_require_premium,
            display_gifts_button: s.display_gifts_button,
            noncontact_peers_paid_stars: s.noncontact_peers_paid_stars,
        })
    }

    /// Imports one or more phone contacts `(phone, first_name, last_name)`.
    pub async fn import_contacts(
        &self,
        contacts: Vec<(String, String, String)>,
    ) -> GramResult<Vec<UserInfo>> {
        let tl_contacts = contacts
            .into_iter()
            .enumerate()
            .map(|(i, (phone, first_name, last_name))| {
                enums::InputContact::InputPhoneContact(Box::new(types::InputPhoneContact {
                    client_id: (i as i64) + 1,
                    phone,
                    first_name,
                    last_name,
                    note: None,
                }))
            })
            .collect();
        let res = self
            .invoke_typed(&functions::contacts::ImportContacts {
                contacts: tl_contacts,
            })
            .await?;
        let enums::contacts::ImportedContacts::ImportedContacts(ic) = res;
        self.cache_users_and_chats(&ic.users, &[]).await;
        Ok(ic
            .users
            .iter()
            .filter_map(|u| match u {
                enums::User::User(usr) => Some(UserInfo::from_tl(usr)),
                _ => None,
            })
            .collect())
    }

    /// Returns the total number of contacts saved on the account.
    pub async fn get_contacts_count(&self) -> GramResult<i32> {
        let list = self.get_contacts().await?;
        Ok(list.len() as i32)
    }

    /// Resolves any peer into `(kind, id, access_hash)` using the multi-stage Rust resolver.
    pub async fn resolve_peer_info(&self, peer: &PeerRef) -> GramResult<(String, i64, i64)> {
        let resolved = self.resolve_peer_ref(peer).await?;
        Ok(match resolved {
            enums::InputPeer::InputPeerSelf => ("self".to_string(), self.self_id(), 0),
            enums::InputPeer::InputPeerUser(u) => ("user".to_string(), u.user_id, u.access_hash),
            enums::InputPeer::InputPeerChat(c) => ("chat".to_string(), -c.chat_id, 0),
            enums::InputPeer::InputPeerChannel(ch) => (
                "channel".to_string(),
                -1_000_000_000_000 - ch.channel_id,
                ch.access_hash,
            ),
            _ => ("unknown".to_string(), 0, 0),
        })
    }

    /// Uploads a local file through the Rust multi-TCP media pool and returns its uploaded descriptor.
    pub async fn save_file(&self, path: &str) -> GramResult<UploadedFileInfo> {
        let uploaded = self
            .upload_via_pool(Path::new(path), None, None, None)
            .await?;
        Ok(match uploaded.input_file {
            enums::InputFile::InputFile(f) => UploadedFileInfo {
                id: f.id,
                parts: f.parts,
                name: f.name,
                is_big: false,
            },
            enums::InputFile::InputFileBig(f) => UploadedFileInfo {
                id: f.id,
                parts: f.parts,
                name: f.name,
                is_big: true,
            },
            enums::InputFile::InputFileStoryDocument(_) => UploadedFileInfo {
                id: 0,
                parts: 0,
                name: uploaded.file_name,
                is_big: false,
            },
        })
    }

    // =========================================================================
    // 4. Stickers Management (Bot & User)
    // =========================================================================

    /// Creates a new sticker set from `(file_id, emoji)` pairs.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_new_sticker_set(
        &self,
        user: &PeerRef,
        title: &str,
        short_name: &str,
        stickers: Vec<(String, String)>,
        masks: bool,
        emojis: bool,
    ) -> GramResult<StickerSetInfo> {
        let user_id = self.resolve_input_user(user).await?;
        let mut items = Vec::with_capacity(stickers.len());
        for (fid, emoji) in stickers {
            let m = decode_file_id(&fid)?;
            items.push(enums::InputStickerSetItem::InputStickerSetItem(Box::new(
                types::InputStickerSetItem {
                    document: enums::InputDocument::InputDocument(Box::new(types::InputDocument {
                        id: m.id,
                        access_hash: m.access_hash,
                        file_reference: m.file_reference,
                    })),
                    emoji,
                    mask_coords: None,
                    keywords: None,
                },
            )));
        }
        let res = self
            .invoke_typed(&functions::stickers::CreateStickerSet {
                masks,
                emojis,
                text_color: false,
                user_id,
                title: title.to_string(),
                short_name: short_name.to_string(),
                thumb: None,
                stickers: items,
                software: Some("GramRs".to_string()),
            })
            .await?;
        match res {
            enums::messages::StickerSet::StickerSet(ss) => {
                Ok(sticker_set_to_info_v4(&ss.set, &ss.documents))
            }
            enums::messages::StickerSet::StickerSetNotModified => Err(GramError::Protocol(
                "sticker set not modified".to_string(),
            )),
        }
    }

    /// Adds a sticker (`file_id`, `emoji`) to an existing sticker set.
    pub async fn add_sticker_to_set(
        &self,
        short_name: &str,
        file_id: &str,
        emoji: &str,
    ) -> GramResult<StickerSetInfo> {
        let m = decode_file_id(file_id)?;
        let res = self
            .invoke_typed(&functions::stickers::AddStickerToSet {
                stickerset: enums::InputStickerSet::InputStickerSetShortName(Box::new(
                    types::InputStickerSetShortName {
                        short_name: short_name.to_string(),
                    },
                )),
                sticker: enums::InputStickerSetItem::InputStickerSetItem(Box::new(
                    types::InputStickerSetItem {
                        document: enums::InputDocument::InputDocument(Box::new(
                            types::InputDocument {
                                id: m.id,
                                access_hash: m.access_hash,
                                file_reference: m.file_reference,
                            },
                        )),
                        emoji: emoji.to_string(),
                        mask_coords: None,
                        keywords: None,
                    },
                )),
            })
            .await?;
        match res {
            enums::messages::StickerSet::StickerSet(ss) => {
                Ok(sticker_set_to_info_v4(&ss.set, &ss.documents))
            }
            enums::messages::StickerSet::StickerSetNotModified => Err(GramError::Protocol(
                "sticker set not modified".to_string(),
            )),
        }
    }

    /// Removes a sticker from its sticker set by `file_id`.
    pub async fn delete_sticker_from_set(&self, file_id: &str) -> GramResult<StickerSetInfo> {
        let m = decode_file_id(file_id)?;
        let res = self
            .invoke_typed(&functions::stickers::RemoveStickerFromSet {
                sticker: enums::InputDocument::InputDocument(Box::new(types::InputDocument {
                    id: m.id,
                    access_hash: m.access_hash,
                    file_reference: m.file_reference,
                })),
            })
            .await?;
        match res {
            enums::messages::StickerSet::StickerSet(ss) => {
                Ok(sticker_set_to_info_v4(&ss.set, &ss.documents))
            }
            enums::messages::StickerSet::StickerSetNotModified => Err(GramError::Protocol(
                "sticker set not modified".to_string(),
            )),
        }
    }

    /// Deletes an entire sticker set by `short_name`.
    pub async fn delete_sticker_set(&self, short_name: &str) -> GramResult<bool> {
        self.invoke_typed(&functions::stickers::DeleteStickerSet {
            stickerset: enums::InputStickerSet::InputStickerSetShortName(Box::new(
                types::InputStickerSetShortName {
                    short_name: short_name.to_string(),
                },
            )),
        })
        .await
    }

    /// Adds or removes a sticker from the user's favorite stickers (`unfave = true` removes).
    pub async fn fave_sticker(&self, file_id: &str, unfave: bool) -> GramResult<bool> {
        let m = decode_file_id(file_id)?;
        self.invoke_typed(&functions::messages::FaveSticker {
            id: enums::InputDocument::InputDocument(Box::new(types::InputDocument {
                id: m.id,
                access_hash: m.access_hash,
                file_reference: m.file_reference,
            })),
            unfave,
        })
        .await
    }

    /// Searches stickers by emoji (e.g. `"🔥"`).
    pub async fn search_stickers(&self, emoticon: &str) -> GramResult<Vec<MediaInfo>> {
        let res = self
            .invoke_typed(&functions::messages::GetStickers {
                emoticon: emoticon.to_string(),
                hash: 0,
            })
            .await?;
        match res {
            enums::messages::Stickers::Stickers(s) => {
                Ok(s.stickers.iter().filter_map(doc_to_media_v4).collect())
            }
            enums::messages::Stickers::StickersNotModified => Ok(Vec::new()),
        }
    }

    // =========================================================================
    // 5. Payments & Gifts Advanced
    // =========================================================================

    /// Creates a shareable payment / Telegram Stars invoice link.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_invoice_link(
        &self,
        title: &str,
        description: &str,
        payload: Vec<u8>,
        currency: &str,
        prices: Vec<(String, i64)>,
        provider_token: Option<String>,
        subscription_period: Option<i32>,
    ) -> GramResult<String> {
        let tl_prices = prices
            .into_iter()
            .map(|(label, amount)| {
                enums::LabeledPrice::LabeledPrice(Box::new(types::LabeledPrice { label, amount }))
            })
            .collect();
        let invoice = enums::Invoice::Invoice(Box::new(types::Invoice {
            test: false,
            name_requested: false,
            phone_requested: false,
            email_requested: false,
            shipping_address_requested: false,
            flexible: false,
            phone_to_provider: false,
            email_to_provider: false,
            recurring: subscription_period.is_some(),
            currency: currency.to_string(),
            prices: tl_prices,
            max_tip_amount: None,
            suggested_tip_amounts: None,
            terms_url: None,
            subscription_period,
        }));
        let invoice_media =
            enums::InputMedia::InputMediaInvoice(Box::new(types::InputMediaInvoice {
                title: title.to_string(),
                description: description.to_string(),
                photo: None,
                invoice,
                payload,
                provider: provider_token,
                provider_data: enums::DataJSON::DataJSON(Box::new(types::DataJSON {
                    data: "{}".to_string(),
                })),
                start_param: None,
                extended_media: None,
            }));
        let res = self
            .invoke_typed(&functions::payments::ExportInvoice { invoice_media })
            .await?;
        let enums::payments::ExportedInvoice::ExportedInvoice(ei) = res;
        Ok(ei.url)
    }

    /// Sends a Star Gift to a user or channel (fetches form + pays with Telegram Stars).
    pub async fn send_gift(
        &self,
        chat: &PeerRef,
        gift_id: i64,
        text: Option<String>,
        hide_my_name: bool,
        pay_for_upgrade: bool,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let message = text.map(|t| {
            enums::TextWithEntities::TextWithEntities(Box::new(types::TextWithEntities {
                text: t,
                entities: Vec::new(),
            }))
        });
        let invoice = enums::InputInvoice::InputInvoiceStarGift(Box::new(
            types::InputInvoiceStarGift {
                hide_name: hide_my_name,
                include_upgrade: pay_for_upgrade,
                peer,
                gift_id,
                message,
            },
        ));
        let form = self
            .invoke_typed(&functions::payments::GetPaymentForm {
                invoice: invoice.clone(),
                theme_params: None,
            })
            .await?;
        let form_id = match form {
            enums::payments::PaymentForm::PaymentFormStars(f) => f.form_id,
            enums::payments::PaymentForm::PaymentForm(f) => f.form_id,
            enums::payments::PaymentForm::PaymentFormStarGift(f) => f.form_id,
        };
        let res = self
            .invoke_typed(&functions::payments::SendStarsForm { form_id, invoice })
            .await?;
        if let enums::payments::PaymentResult::PaymentResult(pr) = res {
            self.ingest_updates_entities(&pr.updates).await;
        }
        Ok(true)
    }

    /// Fetches payment form metadata for a message invoice.
    pub async fn get_payment_form(
        &self,
        chat: &PeerRef,
        message_id: i32,
    ) -> GramResult<PaymentFormInfo> {
        let peer = self.resolve_peer_ref(chat).await?;
        let invoice = enums::InputInvoice::InputInvoiceMessage(Box::new(
            types::InputInvoiceMessage {
                peer,
                msg_id: message_id,
            },
        ));
        let res = self
            .invoke_typed(&functions::payments::GetPaymentForm {
                invoice,
                theme_params: None,
            })
            .await?;
        match res {
            enums::payments::PaymentForm::PaymentForm(f) => {
                let enums::Invoice::Invoice(inv) = f.invoice;
                Ok(PaymentFormInfo {
                    form_id: f.form_id,
                    bot_id: f.bot_id,
                    title: f.title,
                    description: f.description,
                    currency: inv.currency,
                    is_stars: false,
                    url: Some(f.url),
                })
            }
            enums::payments::PaymentForm::PaymentFormStars(f) => {
                let enums::Invoice::Invoice(inv) = f.invoice;
                Ok(PaymentFormInfo {
                    form_id: f.form_id,
                    bot_id: f.bot_id,
                    title: f.title,
                    description: f.description,
                    currency: inv.currency,
                    is_stars: true,
                    url: None,
                })
            }
            enums::payments::PaymentForm::PaymentFormStarGift(f) => {
                let enums::Invoice::Invoice(inv) = f.invoice;
                Ok(PaymentFormInfo {
                    form_id: f.form_id,
                    bot_id: 0,
                    title: "Star Gift".to_string(),
                    description: String::new(),
                    currency: inv.currency,
                    is_stars: true,
                    url: None,
                })
            }
        }
    }

    /// Creates a Layer 222 Star Gift Collection on `peer`.
    pub async fn create_gift_collection(
        &self,
        peer: &PeerRef,
        title: &str,
        msg_ids: Vec<i32>,
    ) -> GramResult<StarGiftCollectionInfo> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let stargift = msg_ids
            .into_iter()
            .map(|msg_id| {
                enums::InputSavedStarGift::InputSavedStarGiftUser(Box::new(
                    types::InputSavedStarGiftUser { msg_id },
                ))
            })
            .collect();
        let res = self
            .invoke_typed(&functions::payments::CreateStarGiftCollection {
                peer: input_peer,
                title: title.to_string(),
                stargift,
            })
            .await?;
        let enums::StarGiftCollection::StarGiftCollection(c) = res;
        Ok(StarGiftCollectionInfo {
            collection_id: c.collection_id,
            title: c.title,
            gifts_count: c.gifts_count,
        })
    }

    /// Lists all Star Gift Collections on `peer`.
    pub async fn get_gift_collections(
        &self,
        peer: &PeerRef,
    ) -> GramResult<Vec<StarGiftCollectionInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::payments::GetStarGiftCollections {
                peer: input_peer,
                hash: 0,
            })
            .await?;
        match res {
            enums::payments::StarGiftCollections::StarGiftCollections(cols) => Ok(cols
                .collections
                .into_iter()
                .map(|c| {
                    let enums::StarGiftCollection::StarGiftCollection(x) = c;
                    StarGiftCollectionInfo {
                        collection_id: x.collection_id,
                        title: x.title,
                        gifts_count: x.gifts_count,
                    }
                })
                .collect()),
            enums::payments::StarGiftCollections::StarGiftCollectionsNotModified => Ok(Vec::new()),
        }
    }

    // =========================================================================
    // 6. Stories Remaining 5 Methods
    // =========================================================================

    /// Replaces the media of an existing story.
    pub async fn edit_story_media(
        &self,
        peer: &PeerRef,
        story_id: i32,
        media_source: &str,
    ) -> GramResult<bool> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let tl_media = self
            .resolve_media_source_to_input_media(media_source, false)
            .await?;
        let updates = self
            .invoke_typed(&functions::stories::EditStory {
                peer: input_peer,
                id: story_id,
                media: Some(tl_media),
                media_areas: None,
                caption: None,
                entities: None,
                privacy_rules: None,
                music: None,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Updates privacy rules of an existing story (`"public"`, `"contacts"`, `"close_friends"`, `"nobody"`).
    pub async fn edit_story_privacy(
        &self,
        peer: &PeerRef,
        story_id: i32,
        privacy: &str,
    ) -> GramResult<bool> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let rules = match privacy.trim().to_ascii_lowercase().as_str() {
            "contacts" => vec![enums::InputPrivacyRule::InputPrivacyValueAllowContacts],
            "close_friends" | "closefriends" => {
                vec![enums::InputPrivacyRule::InputPrivacyValueAllowCloseFriends]
            }
            "nobody" | "private" => vec![enums::InputPrivacyRule::InputPrivacyValueDisallowAll],
            _ => vec![enums::InputPrivacyRule::InputPrivacyValueAllowAll],
        };
        let updates = self
            .invoke_typed(&functions::stories::EditStory {
                peer: input_peer,
                id: story_id,
                media: None,
                media_areas: None,
                caption: None,
                entities: None,
                privacy_rules: Some(rules),
                music: None,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Forwards a story into a chat as a message (`inputMediaStory`).
    pub async fn forward_story(
        &self,
        to_chat: &PeerRef,
        from_chat: &PeerRef,
        story_id: i32,
        caption: Option<String>,
        parse_mode: Option<String>,
        silent: bool,
    ) -> GramResult<i32> {
        let to_peer = self.resolve_peer_ref(to_chat).await?;
        let from_peer = self.resolve_peer_ref(from_chat).await?;
        let media = enums::InputMedia::InputMediaStory(Box::new(types::InputMediaStory {
            peer: from_peer,
            id: story_id,
        }));
        self.send_raw_input_media(to_peer, media, caption, parse_mode, None, None, silent)
            .await
    }

    /// Copies a story's media and caption into a chat without a story-forward header.
    pub async fn copy_story(
        &self,
        to_chat: &PeerRef,
        from_chat: &PeerRef,
        story_id: i32,
        caption: Option<String>,
        parse_mode: Option<String>,
        silent: bool,
    ) -> GramResult<i32> {
        let stories = self.get_stories(from_chat, vec![story_id]).await?;
        let story = stories
            .into_iter()
            .next()
            .ok_or_else(|| GramError::InvalidArgument(format!("story {story_id} not found")))?;
        let media = story.media.ok_or_else(|| {
            GramError::InvalidArgument(format!("story {story_id} has no copyable media"))
        })?;
        let final_caption = caption.or(story.caption);
        self.send_cached_media(
            to_chat,
            &media.file_id(),
            crate::messages::SendMediaOptions {
                caption: final_caption,
                parse_mode,
                silent,
                ..Default::default()
            },
        )
        .await
    }

    /// Lists viewers (and their reactions) for a story.
    pub async fn get_story_views(
        &self,
        peer: &PeerRef,
        story_id: i32,
        query: Option<String>,
        offset: &str,
        limit: i32,
    ) -> GramResult<Vec<StoryViewInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::stories::GetStoryViewsList {
                just_contacts: false,
                reactions_first: false,
                forwards_first: false,
                peer: input_peer,
                q: query,
                id: story_id,
                offset: offset.to_string(),
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::stories::StoryViewsList::StoryViewsList(vl) = res;
        self.cache_users_and_chats(&vl.users, &vl.chats).await;
        Ok(vl
            .views
            .into_iter()
            .filter_map(|v| match v {
                enums::StoryView::StoryView(sv) => {
                    let reaction = sv.reaction.map(|r| match r {
                        enums::Reaction::ReactionEmoji(e) => e.emoticon,
                        enums::Reaction::ReactionCustomEmoji(c) => c.document_id.to_string(),
                        enums::Reaction::ReactionPaid => "stars".to_string(),
                        enums::Reaction::ReactionEmpty => String::new(),
                    });
                    Some(StoryViewInfo {
                        user_id: sv.user_id,
                        date: sv.date,
                        blocked: sv.blocked,
                        blocked_my_stories_from: sv.blocked_my_stories_from,
                        reaction,
                    })
                }
                _ => None,
            })
            .collect())
    }
}
