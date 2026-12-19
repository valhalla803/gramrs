use gramrs_tl::{enums, functions, types};
use rand::RngExt;

use crate::client::TelegramClient;
use crate::errors::{GramError, GramResult};
use crate::formatting::parse_text;
use crate::media::MediaInfo;
use crate::types::{
    AdminLogEventInfo, AvailableEffectInfo, BotInfoResult, BusinessChatLinkInfo,
    BusinessConnectionInfo, ChatInfo, ChatlistInviteInfo, DialogFilterInfo, FoundContactsInfo,
    IncomingMessage, InlineBotResultItem, InlineBotResultsInfo, MessageViewsInfo, PeerRef,
    QuickReplyInfo, ReadParticipantInfo, ShippingOptionInput, StickerSetInfo, TranscribedAudioInfo,
    UserInfo,
};
use crate::updates::{message_from_tl, service_message_from_tl};

fn peer_id_from_tl(peer: &enums::Peer) -> i64 {
    match peer {
        enums::Peer::PeerUser(u) => u.user_id,
        enums::Peer::PeerChat(c) => -c.chat_id,
        enums::Peer::PeerChannel(ch) => -1_000_000_000_000 - ch.channel_id,
    }
}

fn input_peer_id_from_tl(peer: &enums::InputPeer) -> i64 {
    match peer {
        enums::InputPeer::InputPeerUser(u) => u.user_id,
        enums::InputPeer::InputPeerChat(c) => -c.chat_id,
        enums::InputPeer::InputPeerChannel(ch) => -1_000_000_000_000 - ch.channel_id,
        _ => 0,
    }
}

fn doc_to_media(doc: &enums::Document) -> Option<MediaInfo> {
    match doc {
        enums::Document::Document(d) => {
            let mut file_name = None;
            let mut width = None;
            let mut height = None;
            let mut duration = None;
            let mut kind = "sticker".to_string();
            for attr in &d.attributes {
                match attr {
                    enums::DocumentAttribute::DocumentAttributeFilename(f) => {
                        file_name = Some(f.file_name.clone());
                    }
                    enums::DocumentAttribute::DocumentAttributeImageSize(sz) => {
                        width = Some(sz.w);
                        height = Some(sz.h);
                    }
                    enums::DocumentAttribute::DocumentAttributeVideo(v) => {
                        width = Some(v.w);
                        height = Some(v.h);
                        duration = Some(v.duration);
                    }
                    enums::DocumentAttribute::DocumentAttributeCustomEmoji(_) => {
                        kind = "custom_emoji".to_string();
                    }
                    _ => {}
                }
            }
            Some(MediaInfo {
                kind,
                id: d.id,
                access_hash: d.access_hash,
                file_reference: d.file_reference.clone(),
                dc_id: d.dc_id,
                file_name,
                mime_type: Some(d.mime_type.clone()),
                size: d.size,
                thumb_size: String::new(),
                width,
                height,
                duration,
                title: None,
                performer: None,
                origin_chat_id: None,
                origin_message_id: None,
            })
        }
        enums::Document::DocumentEmpty(_) => None,
    }
}

fn sticker_set_from_tl(set: &enums::StickerSet, docs: &[enums::Document]) -> StickerSetInfo {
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
        stickers: docs.iter().filter_map(doc_to_media).collect(),
    }
}

impl TelegramClient {
    // =========================================================================
    // Chat Folders & Shareable Chatlists
    // =========================================================================

    /// Lists all custom chat folders configured on the account.
    pub async fn get_folders(&self) -> GramResult<Vec<DialogFilterInfo>> {
        let res = self
            .invoke_typed(&functions::messages::GetDialogFilters {})
            .await?;
        let enums::messages::DialogFilters::DialogFilters(df) = res;
        let mut out = Vec::new();
        for f in df.filters {
            match f {
                enums::DialogFilter::DialogFilter(x) => {
                    let enums::TextWithEntities::TextWithEntities(t) = x.title;
                    out.push(DialogFilterInfo {
                        id: x.id,
                        title: t.text,
                        emoticon: x.emoticon,
                        color: x.color,
                        is_chatlist: false,
                        contacts: x.contacts,
                        non_contacts: x.non_contacts,
                        groups: x.groups,
                        broadcasts: x.broadcasts,
                        bots: x.bots,
                        exclude_muted: x.exclude_muted,
                        exclude_read: x.exclude_read,
                        exclude_archived: x.exclude_archived,
                        pinned_peer_ids: x.pinned_peers.iter().map(input_peer_id_from_tl).collect(),
                        include_peer_ids: x
                            .include_peers
                            .iter()
                            .map(input_peer_id_from_tl)
                            .collect(),
                        exclude_peer_ids: x
                            .exclude_peers
                            .iter()
                            .map(input_peer_id_from_tl)
                            .collect(),
                    });
                }
                enums::DialogFilter::DialogFilterChatlist(x) => {
                    let enums::TextWithEntities::TextWithEntities(t) = x.title;
                    out.push(DialogFilterInfo {
                        id: x.id,
                        title: t.text,
                        emoticon: x.emoticon,
                        color: x.color,
                        is_chatlist: true,
                        pinned_peer_ids: x.pinned_peers.iter().map(input_peer_id_from_tl).collect(),
                        include_peer_ids: x
                            .include_peers
                            .iter()
                            .map(input_peer_id_from_tl)
                            .collect(),
                        ..Default::default()
                    });
                }
                enums::DialogFilter::DialogFilterDefault => {}
            }
        }
        Ok(out)
    }

    /// Creates or updates a chat folder by `folder_id` (2..=255).
    #[allow(clippy::too_many_arguments)]
    pub async fn update_folder(
        &self,
        folder_id: i32,
        title: &str,
        emoticon: Option<String>,
        color: Option<i32>,
        contacts: bool,
        non_contacts: bool,
        groups: bool,
        broadcasts: bool,
        bots: bool,
        exclude_muted: bool,
        exclude_read: bool,
        exclude_archived: bool,
        include_peers: Vec<PeerRef>,
        exclude_peers: Vec<PeerRef>,
        pinned_peers: Vec<PeerRef>,
    ) -> GramResult<bool> {
        let mut inc = Vec::with_capacity(include_peers.len());
        for p in &include_peers {
            inc.push(self.resolve_peer_ref(p).await?);
        }
        let mut exc = Vec::with_capacity(exclude_peers.len());
        for p in &exclude_peers {
            exc.push(self.resolve_peer_ref(p).await?);
        }
        let mut pin = Vec::with_capacity(pinned_peers.len());
        for p in &pinned_peers {
            pin.push(self.resolve_peer_ref(p).await?);
        }

        let filter = enums::DialogFilter::DialogFilter(Box::new(types::DialogFilter {
            contacts,
            non_contacts,
            groups,
            broadcasts,
            bots,
            exclude_muted,
            exclude_read,
            exclude_archived,
            title_noanimate: false,
            id: folder_id,
            title: enums::TextWithEntities::TextWithEntities(Box::new(types::TextWithEntities {
                text: title.to_string(),
                entities: Vec::new(),
            })),
            emoticon,
            color,
            pinned_peers: pin,
            include_peers: inc,
            exclude_peers: exc,
        }));
        self.invoke_typed(&functions::messages::UpdateDialogFilter {
            id: folder_id,
            filter: Some(filter),
        })
        .await
    }

    /// Deletes a chat folder by `folder_id`.
    pub async fn delete_folder(&self, folder_id: i32) -> GramResult<bool> {
        self.invoke_typed(&functions::messages::UpdateDialogFilter {
            id: folder_id,
            filter: None,
        })
        .await
    }

    /// Reorders chat folders by a list of folder IDs.
    pub async fn reorder_folders(&self, order: Vec<i32>) -> GramResult<bool> {
        self.invoke_typed(&functions::messages::UpdateDialogFiltersOrder { order })
            .await
    }

    /// Exports a shareable folder invite link (`t.me/addlist/...`).
    pub async fn export_folder_link(
        &self,
        folder_id: i32,
        title: &str,
        peers: Vec<PeerRef>,
    ) -> GramResult<String> {
        let mut resolved = Vec::with_capacity(peers.len());
        for p in &peers {
            resolved.push(self.resolve_peer_ref(p).await?);
        }
        let res = self
            .invoke_typed(&functions::chatlists::ExportChatlistInvite {
                chatlist: enums::InputChatlist::InputChatlistDialogFilter(Box::new(
                    types::InputChatlistDialogFilter {
                        filter_id: folder_id,
                    },
                )),
                title: title.to_string(),
                peers: resolved,
            })
            .await?;
        let enums::chatlists::ExportedChatlistInvite::ExportedChatlistInvite(exp) = res;
        let enums::ExportedChatlistInvite::ExportedChatlistInvite(inv) = exp.invite;
        Ok(inv.url)
    }

    /// Deletes a shareable folder invite link by `slug`.
    pub async fn delete_folder_link(&self, folder_id: i32, slug: &str) -> GramResult<bool> {
        self.invoke_typed(&functions::chatlists::DeleteExportedInvite {
            chatlist: enums::InputChatlist::InputChatlistDialogFilter(Box::new(
                types::InputChatlistDialogFilter {
                    filter_id: folder_id,
                },
            )),
            slug: slug.to_string(),
        })
        .await
    }

    /// Checks a shareable folder invite link (`slug`).
    pub async fn check_folder_invite(&self, slug: &str) -> GramResult<ChatlistInviteInfo> {
        let res = self
            .invoke_typed(&functions::chatlists::CheckChatlistInvite {
                slug: slug.to_string(),
            })
            .await?;
        match res {
            enums::chatlists::ChatlistInvite::ChatlistInvite(inv) => {
                self.cache_users_and_chats(&inv.users, &inv.chats).await;
                let enums::TextWithEntities::TextWithEntities(t) = inv.title;
                Ok(ChatlistInviteInfo {
                    title: t.text,
                    emoticon: inv.emoticon,
                    already_joined: false,
                    filter_id: None,
                    peer_ids: inv.peers.iter().map(peer_id_from_tl).collect(),
                    missing_peer_ids: Vec::new(),
                })
            }
            enums::chatlists::ChatlistInvite::ChatlistInviteAlready(inv) => {
                self.cache_users_and_chats(&inv.users, &inv.chats).await;
                Ok(ChatlistInviteInfo {
                    title: String::new(),
                    emoticon: None,
                    already_joined: true,
                    filter_id: Some(inv.filter_id),
                    peer_ids: inv.already_peers.iter().map(peer_id_from_tl).collect(),
                    missing_peer_ids: inv.missing_peers.iter().map(peer_id_from_tl).collect(),
                })
            }
        }
    }

    /// Joins a shareable folder invite by `slug` and target peers.
    pub async fn join_folder(&self, slug: &str, peers: Vec<PeerRef>) -> GramResult<bool> {
        let mut resolved = Vec::with_capacity(peers.len());
        for p in &peers {
            resolved.push(self.resolve_peer_ref(p).await?);
        }
        let updates = self
            .invoke_typed(&functions::chatlists::JoinChatlistInvite {
                slug: slug.to_string(),
                peers: resolved,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Leaves a shared folder and optionally leaves its peers.
    pub async fn leave_folder(&self, folder_id: i32, peers: Vec<PeerRef>) -> GramResult<bool> {
        let mut resolved = Vec::with_capacity(peers.len());
        for p in &peers {
            resolved.push(self.resolve_peer_ref(p).await?);
        }
        let updates = self
            .invoke_typed(&functions::chatlists::LeaveChatlist {
                chatlist: enums::InputChatlist::InputChatlistDialogFilter(Box::new(
                    types::InputChatlistDialogFilter {
                        filter_id: folder_id,
                    },
                )),
                peers: resolved,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    // =========================================================================
    // Telegram Business
    // =========================================================================

    /// Fetches details of a Telegram Business bot connection by `connection_id`.
    pub async fn get_business_connection(
        &self,
        connection_id: &str,
    ) -> GramResult<BusinessConnectionInfo> {
        let updates = self
            .invoke_typed(&functions::account::GetBotBusinessConnection {
                connection_id: connection_id.to_string(),
            })
            .await?;
        self.ingest_updates_entities(&updates).await;

        let extract = |u: &enums::Update| -> Option<BusinessConnectionInfo> {
            if let enums::Update::UpdateBotBusinessConnect(bc) = u {
                let enums::BotBusinessConnection::BotBusinessConnection(c) = &bc.connection;
                return Some(BusinessConnectionInfo {
                    connection_id: c.connection_id.clone(),
                    user_id: c.user_id,
                    dc_id: c.dc_id,
                    date: c.date,
                    disabled: c.disabled,
                });
            }
            None
        };

        match updates {
            enums::Updates::Updates(u) => {
                for upd in &u.updates {
                    if let Some(info) = extract(upd) {
                        return Ok(info);
                    }
                }
            }
            enums::Updates::UpdateShort(s) => {
                if let Some(info) = extract(&s.update) {
                    return Ok(info);
                }
            }
            _ => {}
        }
        Err(GramError::Protocol(
            "business connection update not found in response".to_string(),
        ))
    }

    /// Lists all Telegram Business chat links created by the current account.
    pub async fn get_business_chat_links(&self) -> GramResult<Vec<BusinessChatLinkInfo>> {
        let res = self
            .invoke_typed(&functions::account::GetBusinessChatLinks {})
            .await?;
        let enums::account::BusinessChatLinks::BusinessChatLinks(bl) = res;
        self.cache_users_and_chats(&bl.users, &bl.chats).await;
        Ok(bl
            .links
            .into_iter()
            .map(|l| {
                let enums::BusinessChatLink::BusinessChatLink(x) = l;
                BusinessChatLinkInfo {
                    link: x.link,
                    message: x.message,
                    title: x.title,
                    views: x.views,
                }
            })
            .collect())
    }

    /// Creates a new Telegram Business chat link.
    pub async fn create_business_chat_link(
        &self,
        message: &str,
        title: Option<String>,
        parse_mode: Option<String>,
    ) -> GramResult<BusinessChatLinkInfo> {
        let eff_pm = self.effective_parse_mode(parse_mode.as_deref());
        let (plain, ents) = parse_text(message, eff_pm.as_deref()).map_err(GramError::InvalidArgument)?;
        let res = self
            .invoke_typed(&functions::account::CreateBusinessChatLink {
                link: enums::InputBusinessChatLink::InputBusinessChatLink(Box::new(
                    types::InputBusinessChatLink {
                        message: plain,
                        entities: ents,
                        title,
                    },
                )),
            })
            .await?;
        let enums::BusinessChatLink::BusinessChatLink(x) = res;
        Ok(BusinessChatLinkInfo {
            link: x.link,
            message: x.message,
            title: x.title,
            views: x.views,
        })
    }

    /// Deletes a Telegram Business chat link by `slug`.
    pub async fn delete_business_chat_link(&self, slug: &str) -> GramResult<bool> {
        self.invoke_typed(&functions::account::DeleteBusinessChatLink {
            slug: slug.to_string(),
        })
        .await
    }

    /// Lists all Business Quick Reply shortcuts.
    pub async fn get_quick_replies(&self) -> GramResult<Vec<QuickReplyInfo>> {
        let res = self
            .invoke_typed(&functions::messages::GetQuickReplies { hash: 0 })
            .await?;
        match res {
            enums::messages::QuickReplies::QuickReplies(qr) => {
                self.cache_users_and_chats(&qr.users, &qr.chats).await;
                Ok(qr
                    .quick_replies
                    .into_iter()
                    .map(|q| {
                        let enums::QuickReply::QuickReply(x) = q;
                        QuickReplyInfo {
                            shortcut_id: x.shortcut_id,
                            shortcut: x.shortcut,
                            top_message: x.top_message,
                            count: x.count,
                        }
                    })
                    .collect())
            }
            enums::messages::QuickReplies::QuickRepliesNotModified => Ok(Vec::new()),
        }
    }

    // =========================================================================
    // Stickers & Custom Emoji
    // =========================================================================

    /// Fetches a sticker set by its `short_name`.
    pub async fn get_sticker_set(&self, short_name: &str) -> GramResult<StickerSetInfo> {
        let res = self
            .invoke_typed(&functions::messages::GetStickerSet {
                stickerset: enums::InputStickerSet::InputStickerSetShortName(Box::new(
                    types::InputStickerSetShortName {
                        short_name: short_name.to_string(),
                    },
                )),
                hash: 0,
            })
            .await?;
        match res {
            enums::messages::StickerSet::StickerSet(ss) => {
                Ok(sticker_set_from_tl(&ss.set, &ss.documents))
            }
            enums::messages::StickerSet::StickerSetNotModified => Err(GramError::Protocol(
                "sticker set not modified".to_string(),
            )),
        }
    }

    /// Resolves custom emoji document IDs into `MediaInfo` descriptors.
    pub async fn get_custom_emoji_stickers(
        &self,
        custom_emoji_ids: Vec<i64>,
    ) -> GramResult<Vec<MediaInfo>> {
        let docs = self
            .invoke_typed(&functions::messages::GetCustomEmojiDocuments {
                document_id: custom_emoji_ids,
            })
            .await?;
        Ok(docs.iter().filter_map(doc_to_media).collect())
    }

    /// Searches public sticker sets by query `q`.
    pub async fn search_sticker_sets(
        &self,
        query: &str,
        exclude_featured: bool,
    ) -> GramResult<Vec<StickerSetInfo>> {
        let res = self
            .invoke_typed(&functions::messages::SearchStickerSets {
                exclude_featured,
                q: query.to_string(),
                hash: 0,
            })
            .await?;
        match res {
            enums::messages::FoundStickerSets::FoundStickerSets(fs) => Ok(fs
                .sets
                .iter()
                .map(|cov| match cov {
                    enums::StickerSetCovered::StickerSetCovered(c) => {
                        sticker_set_from_tl(&c.set, &[c.cover.clone()])
                    }
                    enums::StickerSetCovered::StickerSetMultiCovered(c) => {
                        sticker_set_from_tl(&c.set, &c.covers)
                    }
                    enums::StickerSetCovered::StickerSetFullCovered(c) => {
                        sticker_set_from_tl(&c.set, &c.documents)
                    }
                    enums::StickerSetCovered::StickerSetNoCovered(c) => {
                        sticker_set_from_tl(&c.set, &[])
                    }
                })
                .collect()),
            enums::messages::FoundStickerSets::FoundStickerSetsNotModified => Ok(Vec::new()),
        }
    }

    /// Lists the current user's favorite stickers.
    pub async fn get_faved_stickers(&self) -> GramResult<Vec<MediaInfo>> {
        let res = self
            .invoke_typed(&functions::messages::GetFavedStickers { hash: 0 })
            .await?;
        match res {
            enums::messages::FavedStickers::FavedStickers(fs) => {
                Ok(fs.stickers.iter().filter_map(doc_to_media).collect())
            }
            enums::messages::FavedStickers::FavedStickersNotModified => Ok(Vec::new()),
        }
    }

    /// Lists the current user's recent stickers.
    pub async fn get_recent_stickers(&self, attached: bool) -> GramResult<Vec<MediaInfo>> {
        let res = self
            .invoke_typed(&functions::messages::GetRecentStickers { attached, hash: 0 })
            .await?;
        match res {
            enums::messages::RecentStickers::RecentStickers(rs) => {
                Ok(rs.stickers.iter().filter_map(doc_to_media).collect())
            }
            enums::messages::RecentStickers::RecentStickersNotModified => Ok(Vec::new()),
        }
    }

    /// Clears the current user's recent stickers list.
    pub async fn clear_recent_stickers(&self, attached: bool) -> GramResult<bool> {
        self.invoke_typed(&functions::messages::ClearRecentStickers { attached })
            .await
    }

    // =========================================================================
    // Advanced Messages: Translate, Transcribe, Drafts, Scheduled, Effects,
    // Read Participants, History, Views, Discussion, Layer 222 Checklists/Todo
    // =========================================================================

    /// Translates arbitrary text to `to_lang` (ISO 639-1 code, e.g. `"en"`, `"ar"`).
    pub async fn translate_text(&self, text: &str, to_lang: &str) -> GramResult<String> {
        let res = self
            .invoke_typed(&functions::messages::TranslateText {
                peer: None,
                id: None,
                text: Some(vec![enums::TextWithEntities::TextWithEntities(Box::new(
                    types::TextWithEntities {
                        text: text.to_string(),
                        entities: Vec::new(),
                    },
                ))]),
                to_lang: to_lang.to_string(),
                tone: None,
            })
            .await?;
        let enums::messages::TranslatedText::TranslateResult(tr) = res;
        Ok(tr
            .result
            .into_iter()
            .next()
            .map(|x| {
                let enums::TextWithEntities::TextWithEntities(t) = x;
                t.text
            })
            .unwrap_or_default())
    }

    /// Translates a specific message in `chat` to `to_lang`.
    pub async fn translate_message_text(
        &self,
        chat: &PeerRef,
        msg_id: i32,
        to_lang: &str,
    ) -> GramResult<String> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::TranslateText {
                peer: Some(peer),
                id: Some(vec![msg_id]),
                text: None,
                to_lang: to_lang.to_string(),
                tone: None,
            })
            .await?;
        let enums::messages::TranslatedText::TranslateResult(tr) = res;
        Ok(tr
            .result
            .into_iter()
            .next()
            .map(|x| {
                let enums::TextWithEntities::TextWithEntities(t) = x;
                t.text
            })
            .unwrap_or_default())
    }

    /// Transcribes a voice note or video note message using Telegram's speech-to-text API.
    pub async fn transcribe_audio(
        &self,
        chat: &PeerRef,
        msg_id: i32,
    ) -> GramResult<TranscribedAudioInfo> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::TranscribeAudio { peer, msg_id })
            .await?;
        let enums::messages::TranscribedAudio::TranscribedAudio(t) = res;
        Ok(TranscribedAudioInfo {
            transcription_id: t.transcription_id,
            text: t.text,
            pending: t.pending,
            trial_remains_num: t.trial_remains_num,
            trial_remains_until_date: t.trial_remains_until_date,
        })
    }

    /// Saves or clears a message draft in `chat`.
    pub async fn save_draft(
        &self,
        chat: &PeerRef,
        text: &str,
        reply_to_message_id: Option<i32>,
        no_webpage: bool,
        parse_mode: Option<String>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let eff_pm = self.effective_parse_mode(parse_mode.as_deref());
        let (plain, ents) = parse_text(text, eff_pm.as_deref()).map_err(GramError::InvalidArgument)?;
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
        self.invoke_typed(&functions::messages::SaveDraft {
            no_webpage,
            invert_media: false,
            reply_to,
            peer,
            message: plain,
            entities: ents,
            media: None,
            effect: None,
            suggested_post: None,
            rich_message: None,
        })
        .await
    }

    /// Retrieves scheduled messages in `chat`.
    pub async fn get_scheduled_messages(&self, chat: &PeerRef) -> GramResult<Vec<IncomingMessage>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::GetScheduledHistory { peer, hash: 0 })
            .await?;
        self.extract_messages_vec(res).await
    }

    /// Deletes one or more scheduled messages in `chat`.
    pub async fn delete_scheduled_messages(
        &self,
        chat: &PeerRef,
        msg_ids: Vec<i32>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let updates = self
            .invoke_typed(&functions::messages::DeleteScheduledMessages { peer, id: msg_ids })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Lists all available Telegram message effects (confetti, fire, hearts, etc.).
    pub async fn get_available_effects(&self) -> GramResult<Vec<AvailableEffectInfo>> {
        let res = self
            .invoke_typed(&functions::messages::GetAvailableEffects { hash: 0 })
            .await?;
        match res {
            enums::messages::AvailableEffects::AvailableEffects(ae) => Ok(ae
                .effects
                .into_iter()
                .map(|e| {
                    let enums::AvailableEffect::AvailableEffect(x) = e;
                    AvailableEffectInfo {
                        id: x.id,
                        emoticon: x.emoticon,
                        premium_required: x.premium_required,
                        effect_sticker_id: x.effect_sticker_id,
                        effect_animation_id: x.effect_animation_id,
                    }
                })
                .collect()),
            enums::messages::AvailableEffects::AvailableEffectsNotModified => Ok(Vec::new()),
        }
    }

    /// Lists users who have read a specific group message.
    pub async fn get_message_read_participants(
        &self,
        chat: &PeerRef,
        msg_id: i32,
    ) -> GramResult<Vec<ReadParticipantInfo>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::GetMessageReadParticipants { peer, msg_id })
            .await?;
        Ok(res
            .into_iter()
            .map(|r| {
                let enums::ReadParticipantDate::ReadParticipantDate(x) = r;
                ReadParticipantInfo {
                    user_id: x.user_id,
                    date: x.date,
                }
            })
            .collect())
    }

    /// Clears or deletes a chat's message history.
    pub async fn delete_chat_history(
        &self,
        chat: &PeerRef,
        just_clear: bool,
        revoke: bool,
        max_id: i32,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::DeleteHistory {
                just_clear,
                revoke,
                peer,
                max_id,
                min_date: None,
                max_date: None,
            })
            .await?;
        let enums::messages::AffectedHistory::AffectedHistory(ah) = res;
        Ok(ah.pts_count)
    }

    /// Fetches (and optionally increments) view/forward/reply counts for channel messages.
    pub async fn view_messages(
        &self,
        chat: &PeerRef,
        msg_ids: Vec<i32>,
        increment: bool,
    ) -> GramResult<Vec<MessageViewsInfo>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::GetMessagesViews {
                peer,
                id: msg_ids,
                increment,
            })
            .await?;
        let enums::messages::MessageViews::MessageViews(mv) = res;
        self.cache_users_and_chats(&mv.users, &mv.chats).await;
        Ok(mv
            .views
            .into_iter()
            .map(|v| {
                let enums::MessageViews::MessageViews(x) = v;
                let replies_count = x.replies.map(|r| {
                    let enums::MessageReplies::MessageReplies(mr) = r;
                    mr.replies
                });
                MessageViewsInfo {
                    views: x.views,
                    forwards: x.forwards,
                    replies_count,
                }
            })
            .collect())
    }

    /// Marks all mentions in `chat` as read.
    pub async fn read_mentions(
        &self,
        chat: &PeerRef,
        top_msg_id: Option<i32>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        self.invoke_typed(&functions::messages::ReadMentions { peer, top_msg_id })
            .await?;
        Ok(true)
    }

    /// Marks all unread reactions in `chat` as read.
    pub async fn read_reactions(
        &self,
        chat: &PeerRef,
        top_msg_id: Option<i32>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        self.invoke_typed(&functions::messages::ReadReactions {
            peer,
            top_msg_id,
            saved_peer_id: None,
        })
        .await?;
        Ok(true)
    }

    /// Retrieves the discussion thread message linked to a channel post.
    pub async fn get_discussion_message(
        &self,
        chat: &PeerRef,
        msg_id: i32,
    ) -> GramResult<Option<IncomingMessage>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::GetDiscussionMessage { peer, msg_id })
            .await?;
        let enums::messages::DiscussionMessage::DiscussionMessage(dm) = res;
        self.cache_users_and_chats(&dm.users, &dm.chats).await;
        let peers = self.get_conn().await?.session_snapshot().await.peers;
        for m in &dm.messages {
            if let enums::Message::Message(msg) = m {
                let mut im = message_from_tl(msg, &peers);
                self.enrich_message(&mut im);
                return Ok(Some(im));
            }
        }
        Ok(None)
    }

    /// Retrieves replies in a discussion thread or comment section.
    pub async fn get_discussion_replies(
        &self,
        chat: &PeerRef,
        msg_id: i32,
        offset_id: i32,
        limit: i32,
    ) -> GramResult<Vec<IncomingMessage>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::GetReplies {
                peer,
                msg_id,
                offset_id,
                offset_date: 0,
                add_offset: 0,
                limit: limit.clamp(1, 100),
                max_id: 0,
                min_id: 0,
                hash: 0,
            })
            .await?;
        self.extract_messages_vec(res).await
    }

    /// Retrieves all messages belonging to the same media group (album) as `msg_id`.
    pub async fn get_media_group(
        &self,
        chat: &PeerRef,
        msg_id: i32,
    ) -> GramResult<Vec<IncomingMessage>> {
        let start = (msg_id - 9).max(1);
        let ids: Vec<i32> = (start..=(msg_id + 9)).collect();
        let msgs = self.get_messages(chat, ids).await?;
        let target_gid = msgs
            .iter()
            .find(|m| m.id == msg_id)
            .and_then(|m| m.grouped_id);
        match target_gid {
            Some(gid) => {
                let mut group: Vec<IncomingMessage> = msgs
                    .into_iter()
                    .filter(|m| m.grouped_id == Some(gid))
                    .collect();
                group.sort_by_key(|m| m.id);
                Ok(group)
            }
            None => Err(GramError::InvalidArgument(format!(
                "message {msg_id} does not belong to a media group"
            ))),
        }
    }

    /// Sends a screenshot notification to a private chat.
    pub async fn send_screenshot_notification(
        &self,
        chat: &PeerRef,
        reply_to_msg_id: i32,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let random_id: i64 = rand::rng().random();
        let updates = self
            .invoke_typed(&functions::messages::SendScreenshotNotification {
                peer,
                reply_to: enums::InputReplyTo::InputReplyToMessage(Box::new(
                    types::InputReplyToMessage {
                        reply_to_msg_id,
                        top_msg_id: None,
                        reply_to_peer_id: None,
                        quote_text: None,
                        quote_entities: None,
                        quote_offset: None,
                        monoforum_peer_id: None,
                        todo_item_id: None,
                        poll_option: None,
                        quote_rich: None,
                    },
                )),
                random_id,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Layer 222 Checklist / Todo: marks checklist tasks as completed or incomplete.
    pub async fn mark_checklist_tasks_as_done(
        &self,
        chat: &PeerRef,
        msg_id: i32,
        completed: Vec<i32>,
        incompleted: Vec<i32>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let updates = self
            .invoke_typed(&functions::messages::ToggleTodoCompleted {
                peer,
                msg_id,
                completed,
                incompleted,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Layer 222 Checklist / Todo: appends new tasks `(id, title)` to a checklist message.
    pub async fn add_checklist_tasks(
        &self,
        chat: &PeerRef,
        msg_id: i32,
        tasks: Vec<(i32, String)>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let list = tasks
            .into_iter()
            .map(|(id, title)| {
                enums::TodoItem::TodoItem(Box::new(types::TodoItem {
                    id,
                    title: enums::TextWithEntities::TextWithEntities(Box::new(
                        types::TextWithEntities {
                            text: title,
                            entities: Vec::new(),
                        },
                    )),
                }))
            })
            .collect();
        let updates = self
            .invoke_typed(&functions::messages::AppendTodoList { peer, msg_id, list })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    // =========================================================================
    // Advanced Chats: Online Count, Similar Channels, Send-As, Protected Content,
    // History TTL, Delete Channel, Forum Close/Reopen, Admin Event Log
    // =========================================================================

    /// Returns the number of currently online members in a group/supergroup.
    pub async fn get_chat_online_count(&self, chat: &PeerRef) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::GetOnlines { peer })
            .await?;
        let enums::ChatOnlines::ChatOnlines(co) = res;
        Ok(co.onlines)
    }

    /// Returns recommended channels similar to `channel` (or general recommendations if `None`).
    pub async fn get_similar_channels(
        &self,
        channel: Option<&PeerRef>,
    ) -> GramResult<Vec<ChatInfo>> {
        let ch = match channel {
            Some(p) => Some(self.resolve_input_channel(p).await?),
            None => None,
        };
        let res = self
            .invoke_typed(&functions::channels::GetChannelRecommendations { channel: ch })
            .await?;
        let chats = match res {
            enums::messages::Chats::Chats(c) => c.chats,
            enums::messages::Chats::ChatsSlice(c) => c.chats,
        };
        self.cache_users_and_chats(&[], &chats).await;
        let mut out = Vec::new();
        for c in &chats {
            match c {
                enums::Chat::Channel(ch) => out.push(ChatInfo::from_tl_channel(ch)),
                enums::Chat::Chat(ch) => out.push(ChatInfo::from_tl_chat(ch)),
                _ => {}
            }
        }
        Ok(out)
    }

    /// Lists available "Send As" peers (channels/personal account) for posting in `chat`.
    pub async fn get_send_as_chats(&self, chat: &PeerRef) -> GramResult<Vec<ChatInfo>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::channels::GetSendAs {
                for_paid_reactions: false,
                for_live_stories: false,
                peer,
            })
            .await?;
        let enums::channels::SendAsPeers::SendAsPeers(sap) = res;
        self.cache_users_and_chats(&sap.users, &sap.chats).await;
        let mut out = Vec::new();
        for c in &sap.chats {
            match c {
                enums::Chat::Channel(ch) => out.push(ChatInfo::from_tl_channel(ch)),
                enums::Chat::Chat(ch) => out.push(ChatInfo::from_tl_chat(ch)),
                _ => {}
            }
        }
        for u in &sap.users {
            if let enums::User::User(usr) = u {
                out.push(ChatInfo::from_tl_user(usr));
            }
        }
        Ok(out)
    }

    /// Sets the default "Send As" peer when sending messages in `chat`.
    pub async fn set_send_as_chat(&self, chat: &PeerRef, send_as: &PeerRef) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let sa = self.resolve_peer_ref(send_as).await?;
        self.invoke_typed(&functions::messages::SaveDefaultSendAs { peer, send_as: sa })
            .await
    }

    /// Permanently deletes a channel or supergroup owned by the current user.
    pub async fn delete_channel(&self, chat: &PeerRef) -> GramResult<bool> {
        let channel = self.resolve_input_channel(chat).await?;
        let updates = self
            .invoke_typed(&functions::channels::DeleteChannel { channel })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Enables or disables content protection (no forwarding/saving) in a chat.
    pub async fn set_chat_protected_content(
        &self,
        chat: &PeerRef,
        enabled: bool,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let updates = self
            .invoke_typed(&functions::messages::ToggleNoForwards {
                peer,
                enabled,
                request_msg_id: None,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Sets the auto-delete message timer (`period` in seconds; `0` disables).
    pub async fn set_chat_ttl(&self, chat: &PeerRef, period: i32) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let updates = self
            .invoke_typed(&functions::messages::SetHistoryTTL { peer, period })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Closes a forum topic.
    pub async fn close_forum_topic(&self, chat: &PeerRef, topic_id: i32) -> GramResult<bool> {
        self.edit_forum_topic(chat, topic_id, None, None, Some(true), None)
            .await
    }

    /// Reopens a closed forum topic.
    pub async fn reopen_forum_topic(&self, chat: &PeerRef, topic_id: i32) -> GramResult<bool> {
        self.edit_forum_topic(chat, topic_id, None, None, Some(false), None)
            .await
    }

    /// Retrieves recent admin log events for a channel or supergroup.
    pub async fn get_chat_event_log(
        &self,
        chat: &PeerRef,
        query: &str,
        limit: i32,
        max_id: i64,
        min_id: i64,
    ) -> GramResult<Vec<AdminLogEventInfo>> {
        let channel = self.resolve_input_channel(chat).await?;
        let res = self
            .invoke_typed(&functions::channels::GetAdminLog {
                channel,
                q: query.to_string(),
                events_filter: None,
                admins: None,
                max_id,
                min_id,
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::channels::AdminLogResults::AdminLogResults(alr) = res;
        self.cache_users_and_chats(&alr.users, &alr.chats).await;
        Ok(alr
            .events
            .into_iter()
            .map(|e| {
                let enums::ChannelAdminLogEvent::ChannelAdminLogEvent(x) = e;
                AdminLogEventInfo {
                    id: x.id,
                    date: x.date,
                    user_id: x.user_id,
                    action: format!("{:?}", x.action),
                }
            })
            .collect())
    }

    // =========================================================================
    // Bot Payments, Bot Info, Inline Bot Results & Contacts Search
    // =========================================================================

    /// Answers a Bot API pre-checkout query.
    pub async fn answer_pre_checkout_query(
        &self,
        query_id: i64,
        ok: bool,
        error_message: Option<String>,
    ) -> GramResult<bool> {
        self.invoke_typed(&functions::messages::SetBotPrecheckoutResults {
            success: ok,
            query_id,
            error: error_message,
        })
        .await
    }

    /// Answers a Bot API shipping query.
    pub async fn answer_shipping_query(
        &self,
        query_id: i64,
        shipping_options: Option<Vec<ShippingOptionInput>>,
        error_message: Option<String>,
    ) -> GramResult<bool> {
        let opts = shipping_options.map(|list| {
            list.into_iter()
                .map(|o| {
                    enums::ShippingOption::ShippingOption(Box::new(types::ShippingOption {
                        id: o.id,
                        title: o.title,
                        prices: o
                            .prices
                            .into_iter()
                            .map(|(label, amount)| {
                                enums::LabeledPrice::LabeledPrice(Box::new(types::LabeledPrice {
                                    label,
                                    amount,
                                }))
                            })
                            .collect(),
                    }))
                })
                .collect()
        });
        self.invoke_typed(&functions::messages::SetBotShippingResults {
            query_id,
            error: error_message,
            shipping_options: opts,
        })
        .await
    }

    /// Fetches a bot's localized name, about text, and description.
    pub async fn get_bot_info(
        &self,
        bot: Option<&PeerRef>,
        lang_code: &str,
    ) -> GramResult<BotInfoResult> {
        let input_bot = match bot {
            Some(p) => Some(self.resolve_input_user(p).await?),
            None => None,
        };
        let res = self
            .invoke_typed(&functions::bots::GetBotInfo {
                bot: input_bot,
                lang_code: lang_code.to_string(),
            })
            .await?;
        let enums::bots::BotInfo::BotInfo(bi) = res;
        Ok(BotInfoResult {
            name: bi.name,
            about: bi.about,
            description: bi.description,
        })
    }

    /// Updates a bot's localized name, about text, and/or description.
    pub async fn set_bot_info(
        &self,
        bot: Option<&PeerRef>,
        lang_code: &str,
        name: Option<String>,
        about: Option<String>,
        description: Option<String>,
    ) -> GramResult<bool> {
        let input_bot = match bot {
            Some(p) => Some(self.resolve_input_user(p).await?),
            None => None,
        };
        self.invoke_typed(&functions::bots::SetBotInfo {
            bot: input_bot,
            lang_code: lang_code.to_string(),
            name,
            about,
            description,
        })
        .await
    }

    /// Queries an inline bot (`@bot query`) and returns its inline results.
    pub async fn get_inline_bot_results(
        &self,
        bot: &PeerRef,
        chat: &PeerRef,
        query: &str,
        offset: &str,
    ) -> GramResult<InlineBotResultsInfo> {
        let input_bot = self.resolve_input_user(bot).await?;
        let peer = self.resolve_peer_ref(chat).await?;
        let res = self
            .invoke_typed(&functions::messages::GetInlineBotResults {
                bot: input_bot,
                peer,
                geo_point: None,
                query: query.to_string(),
                offset: offset.to_string(),
            })
            .await?;
        let enums::messages::BotResults::BotResults(br) = res;
        self.cache_users_and_chats(&br.users, &[]).await;
        let results = br
            .results
            .into_iter()
            .map(|r| match r {
                enums::BotInlineResult::BotInlineResult(x) => InlineBotResultItem {
                    id: x.id,
                    result_type: x.r#type,
                    title: x.title,
                    description: x.description,
                    url: x.url,
                },
                enums::BotInlineResult::BotInlineMediaResult(x) => InlineBotResultItem {
                    id: x.id,
                    result_type: x.r#type,
                    title: x.title,
                    description: x.description,
                    url: None,
                },
            })
            .collect();
        Ok(InlineBotResultsInfo {
            query_id: br.query_id,
            gallery: br.gallery,
            next_offset: br.next_offset,
            cache_time: br.cache_time,
            results,
        })
    }

    /// Sends a chosen inline bot result into `chat`.
    pub async fn send_inline_bot_result(
        &self,
        chat: &PeerRef,
        query_id: i64,
        result_id: &str,
        reply_to_message_id: Option<i32>,
        silent: bool,
        hide_via: bool,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let random_id: i64 = rand::rng().random();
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
        let updates = self
            .invoke_typed(&functions::messages::SendInlineBotResult {
                silent,
                background: false,
                clear_draft: false,
                hide_via,
                peer,
                reply_to,
                random_id,
                query_id,
                id: result_id.to_string(),
                schedule_date: None,
                send_as: None,
                quick_reply_shortcut: None,
                allow_paid_stars: None,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Searches global users, bots, and public channels/groups by username or title.
    pub async fn search_contacts(&self, query: &str, limit: i32) -> GramResult<FoundContactsInfo> {
        let res = self
            .invoke_typed(&functions::contacts::Search {
                bots: false,
                broadcasts: false,
                q: query.to_string(),
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::contacts::Found::Found(f) = res;
        self.cache_users_and_chats(&f.users, &f.chats).await;
        let users = f
            .users
            .iter()
            .filter_map(|u| match u {
                enums::User::User(usr) => Some(UserInfo::from_tl(usr)),
                _ => None,
            })
            .collect();
        let chats = f
            .chats
            .iter()
            .filter_map(|c| match c {
                enums::Chat::Channel(ch) => Some(ChatInfo::from_tl_channel(ch)),
                enums::Chat::Chat(ch) => Some(ChatInfo::from_tl_chat(ch)),
                _ => None,
            })
            .collect();
        Ok(FoundContactsInfo { users, chats })
    }

    async fn extract_messages_vec(
        &self,
        res: enums::messages::Messages,
    ) -> GramResult<Vec<IncomingMessage>> {
        let (messages, users, chats) = match res {
            enums::messages::Messages::Messages(m) => (m.messages, m.users, m.chats),
            enums::messages::Messages::MessagesSlice(m) => (m.messages, m.users, m.chats),
            enums::messages::Messages::ChannelMessages(m) => (m.messages, m.users, m.chats),
            enums::messages::Messages::MessagesNotModified(_) => return Ok(Vec::new()),
        };
        self.cache_users_and_chats(&users, &chats).await;
        let peers = self.get_conn().await?.session_snapshot().await.peers;
        let mut out = Vec::with_capacity(messages.len());
        for m in &messages {
            match m {
                enums::Message::Message(msg) => {
                    let mut im = message_from_tl(msg, &peers);
                    self.enrich_message(&mut im);
                    out.push(im);
                }
                enums::Message::MessageService(svc) => {
                    let mut im = service_message_from_tl(svc, &peers);
                    self.enrich_message(&mut im);
                    out.push(im);
                }
                enums::Message::MessageEmpty(_) => {}
            }
        }
        Ok(out)
    }
}
