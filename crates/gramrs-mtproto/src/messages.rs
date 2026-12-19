use std::path::Path;
use std::time::Duration;

use gramrs_tl::{enums, functions, types};

use crate::client::TelegramClient;
use crate::errors::{GramError, GramResult};
use crate::file_id::decode_file_id;
use crate::filters::FilterExpr;
use crate::formatting::parse_text;
use crate::media::{self, ProgressCallback};
use crate::types::{
    IncomingEvent, IncomingMessage, InputAlbumItem, PeerRef, ReactionInput, ReplyMarkupInput,
};
use crate::updates::{message_from_tl, service_message_from_tl};
use crate::waiter::{WaiterKind, WaiterSpec};

/// Rich message content (Telegram Layer 225+ / Bot API 10.1+ Rich Messages).
#[derive(Clone, Debug)]
pub enum RichMessageInput {
    Markdown {
        text: String,
        rtl: bool,
        noautolink: bool,
        /// Optional `(rich_id, file_id)` pairs referenced as `tg://photo?id=<rich_id>` or `tg://document?id=<rich_id>`.
        files: Vec<(String, String)>,
    },
    Html {
        text: String,
        rtl: bool,
        noautolink: bool,
        /// Optional `(rich_id, file_id)` pairs referenced as `tg://photo?id=<rich_id>` or `tg://document?id=<rich_id>`.
        files: Vec<(String, String)>,
    },
    Blocks {
        blocks: Vec<crate::types::RichBlockSpec>,
        rtl: bool,
        noautolink: bool,
    },
}

fn plain_rich_text(s: &str) -> enums::RichText {
    if s.is_empty() {
        enums::RichText::TextEmpty
    } else {
        enums::RichText::TextPlain(Box::new(types::TextPlain {
            text: s.to_string(),
        }))
    }
}

fn empty_page_caption() -> enums::PageCaption {
    enums::PageCaption::PageCaption(Box::new(types::PageCaption {
        text: enums::RichText::TextEmpty,
        credit: enums::RichText::TextEmpty,
    }))
}

fn rich_block_spec_to_tl(spec: &crate::types::RichBlockSpec) -> enums::PageBlock {
    let txt = spec.text.as_deref().unwrap_or("");
    match spec.kind.to_ascii_lowercase().as_str() {
        "heading1" | "h1" => enums::PageBlock::PageBlockHeading1(Box::new(types::PageBlockHeading1 {
            text: plain_rich_text(txt),
        })),
        "heading2" | "h2" => enums::PageBlock::PageBlockHeading2(Box::new(types::PageBlockHeading2 {
            text: plain_rich_text(txt),
        })),
        "heading3" | "h3" => enums::PageBlock::PageBlockHeading3(Box::new(types::PageBlockHeading3 {
            text: plain_rich_text(txt),
        })),
        "heading4" | "h4" => enums::PageBlock::PageBlockHeading4(Box::new(types::PageBlockHeading4 {
            text: plain_rich_text(txt),
        })),
        "heading5" | "h5" => enums::PageBlock::PageBlockHeading5(Box::new(types::PageBlockHeading5 {
            text: plain_rich_text(txt),
        })),
        "heading6" | "h6" => enums::PageBlock::PageBlockHeading6(Box::new(types::PageBlockHeading6 {
            text: plain_rich_text(txt),
        })),
        "title" => enums::PageBlock::PageBlockTitle(Box::new(types::PageBlockTitle {
            text: plain_rich_text(txt),
        })),
        "subtitle" => enums::PageBlock::PageBlockSubtitle(Box::new(types::PageBlockSubtitle {
            text: plain_rich_text(txt),
        })),
        "header" => enums::PageBlock::PageBlockHeader(Box::new(types::PageBlockHeader {
            text: plain_rich_text(txt),
        })),
        "subheader" => enums::PageBlock::PageBlockSubheader(Box::new(types::PageBlockSubheader {
            text: plain_rich_text(txt),
        })),
        "kicker" => enums::PageBlock::PageBlockKicker(Box::new(types::PageBlockKicker {
            text: plain_rich_text(txt),
        })),
        "code" | "preformatted" => enums::PageBlock::PageBlockPreformatted(Box::new(
            types::PageBlockPreformatted {
                text: plain_rich_text(txt),
                language: spec.language.clone().unwrap_or_default(),
            },
        )),
        "math" => enums::PageBlock::PageBlockMath(Box::new(types::PageBlockMath {
            source: txt.to_string(),
        })),
        "thinking" => enums::PageBlock::PageBlockThinking(Box::new(types::PageBlockThinking {
            text: plain_rich_text(txt),
        })),
        "blockquote" | "quote" => {
            if !spec.blocks.is_empty() {
                enums::PageBlock::PageBlockBlockquoteBlocks(Box::new(
                    types::PageBlockBlockquoteBlocks {
                        collapsed: spec.collapsed,
                        blocks: spec.blocks.iter().map(rich_block_spec_to_tl).collect(),
                        caption: plain_rich_text(spec.title.as_deref().unwrap_or("")),
                    },
                ))
            } else {
                enums::PageBlock::PageBlockBlockquote(Box::new(types::PageBlockBlockquote {
                    collapsed: spec.collapsed,
                    text: plain_rich_text(txt),
                    caption: plain_rich_text(spec.title.as_deref().unwrap_or("")),
                }))
            }
        }
        "pullquote" => enums::PageBlock::PageBlockPullquote(Box::new(types::PageBlockPullquote {
            text: plain_rich_text(txt),
            caption: plain_rich_text(spec.title.as_deref().unwrap_or("")),
        })),
        "footer" => enums::PageBlock::PageBlockFooter(Box::new(types::PageBlockFooter {
            text: plain_rich_text(txt),
        })),
        "divider" | "hr" => enums::PageBlock::PageBlockDivider,
        "details" => enums::PageBlock::PageBlockDetails(Box::new(types::PageBlockDetails {
            open: spec.open,
            title: plain_rich_text(spec.title.as_deref().unwrap_or(txt)),
            blocks: spec.blocks.iter().map(rich_block_spec_to_tl).collect(),
        })),
        "list" | "task_list" | "checklist" => {
            let is_task = spec.kind.eq_ignore_ascii_case("task_list")
                || spec.kind.eq_ignore_ascii_case("checklist");
            let items = spec
                .items
                .iter()
                .map(|it| {
                    enums::PageListItem::PageListItemText(Box::new(types::PageListItemText {
                        checkbox: it.checkbox || is_task,
                        checked: it.checked,
                        text: plain_rich_text(&it.text),
                    }))
                })
                .collect();
            enums::PageBlock::PageBlockList(Box::new(types::PageBlockList { items }))
        }
        "ordered_list" | "ol" => {
            let items = spec
                .items
                .iter()
                .enumerate()
                .map(|(idx, it)| {
                    enums::PageListOrderedItem::PageListOrderedItemText(Box::new(
                        types::PageListOrderedItemText {
                            checkbox: it.checkbox,
                            checked: it.checked,
                            num: Some(format!("{}.", idx + 1)),
                            text: plain_rich_text(&it.text),
                            value: Some((idx + 1) as i32),
                            r#type: None,
                        },
                    ))
                })
                .collect();
            enums::PageBlock::PageBlockOrderedList(Box::new(types::PageBlockOrderedList {
                reversed: false,
                items,
                start: Some(1),
                r#type: None,
            }))
        }
        "table" => {
            let rows = spec
                .rows
                .iter()
                .enumerate()
                .map(|(row_idx, row)| {
                    let cells = row
                        .iter()
                        .map(|cell| {
                            enums::PageTableCell::PageTableCell(Box::new(types::PageTableCell {
                                header: row_idx == 0,
                                align_center: false,
                                align_right: false,
                                valign_middle: false,
                                valign_bottom: false,
                                text: Some(plain_rich_text(cell)),
                                colspan: None,
                                rowspan: None,
                            }))
                        })
                        .collect();
                    enums::PageTableRow::PageTableRow(Box::new(types::PageTableRow { cells }))
                })
                .collect();
            enums::PageBlock::PageBlockTable(Box::new(types::PageBlockTable {
                bordered: spec.bordered,
                striped: spec.striped,
                compact: spec.compact,
                title: plain_rich_text(spec.title.as_deref().unwrap_or("")),
                rows,
            }))
        }
        "map" => enums::PageBlock::InputPageBlockMap(Box::new(types::InputPageBlockMap {
            geo: enums::InputGeoPoint::InputGeoPoint(Box::new(types::InputGeoPoint {
                lat: spec.lat.unwrap_or(0.0),
                long: spec.long.unwrap_or(0.0),
                accuracy_radius: None,
            })),
            zoom: spec.zoom.unwrap_or(13),
            w: spec.w.unwrap_or(600),
            h: spec.h.unwrap_or(400),
            caption: if let Some(cap) = spec.title.as_deref() {
                enums::PageCaption::PageCaption(Box::new(types::PageCaption {
                    text: plain_rich_text(cap),
                    credit: enums::RichText::TextEmpty,
                }))
            } else {
                empty_page_caption()
            },
        })),
        _ => enums::PageBlock::PageBlockParagraph(Box::new(types::PageBlockParagraph {
            text: plain_rich_text(txt),
        })),
    }
}

impl RichMessageInput {
    pub fn into_tl(&self) -> GramResult<enums::InputRichMessage> {
        if let Self::Blocks { blocks, rtl, noautolink } = self {
            return Ok(enums::InputRichMessage::InputRichMessage(Box::new(
                types::InputRichMessage {
                    rtl: *rtl,
                    noautolink: *noautolink,
                    blocks: blocks.iter().map(rich_block_spec_to_tl).collect(),
                    photos: None,
                    documents: None,
                    users: None,
                },
            )));
        }
        let raw_files = match self {
            Self::Markdown { files, .. } | Self::Html { files, .. } => files,
            Self::Blocks { .. } => unreachable!(),
        };
        let tl_files: Option<Vec<enums::InputRichFile>> = if raw_files.is_empty() {
            None
        } else {
            let mut out = Vec::with_capacity(raw_files.len());
            for (rich_id, file_id) in raw_files {
                let info = decode_file_id(file_id)?;
                if info.kind == "photo" {
                    out.push(enums::InputRichFile::InputRichFilePhoto(Box::new(
                        types::InputRichFilePhoto {
                            id: rich_id.clone(),
                            photo: enums::InputPhoto::InputPhoto(Box::new(types::InputPhoto {
                                id: info.id,
                                access_hash: info.access_hash,
                                file_reference: info.file_reference,
                            })),
                        },
                    )));
                } else {
                    out.push(enums::InputRichFile::InputRichFileDocument(Box::new(
                        types::InputRichFileDocument {
                            id: rich_id.clone(),
                            document: enums::InputDocument::InputDocument(Box::new(
                                types::InputDocument {
                                    id: info.id,
                                    access_hash: info.access_hash,
                                    file_reference: info.file_reference,
                                },
                            )),
                        },
                    )));
                }
            }
            Some(out)
        };

        Ok(match self {
            Self::Markdown {
                text,
                rtl,
                noautolink,
                ..
            } => enums::InputRichMessage::InputRichMessageMarkdown(Box::new(
                types::InputRichMessageMarkdown {
                    rtl: *rtl,
                    noautolink: *noautolink,
                    markdown: text.clone(),
                    files: tl_files,
                },
            )),
            Self::Html {
                text,
                rtl,
                noautolink,
                ..
            } => enums::InputRichMessage::InputRichMessageHTML(Box::new(
                types::InputRichMessageHTML {
                    rtl: *rtl,
                    noautolink: *noautolink,
                    html: text.clone(),
                    files: tl_files,
                },
            )),
            Self::Blocks { .. } => unreachable!(),
        })
    }

    pub fn raw_text(&self) -> &str {
        match self {
            Self::Markdown { text, .. } | Self::Html { text, .. } => text.as_str(),
            Self::Blocks { .. } => "",
        }
    }
}

/// Options for sending a text message.
#[derive(Clone, Debug, Default)]
pub struct SendMessageOptions {
    pub reply_to_message_id: Option<i32>,
    pub message_thread_id: Option<i32>,
    pub quote_text: Option<String>,
    pub parse_mode: Option<String>,
    pub reply_markup: Option<ReplyMarkupInput>,
    pub disable_web_page_preview: bool,
    pub silent: bool,
    pub protect_content: bool,
    pub invert_media: bool,
    pub schedule_date: Option<i32>,
    pub effect_id: Option<i64>,
}

/// Options for sending media (photo/video/document/audio/voice/video_note/animation/sticker/cached).
#[derive(Clone, Default)]
pub struct SendMediaOptions {
    pub caption: Option<String>,
    pub parse_mode: Option<String>,
    pub reply_to_message_id: Option<i32>,
    pub message_thread_id: Option<i32>,
    pub reply_markup: Option<ReplyMarkupInput>,
    pub silent: bool,
    pub protect_content: bool,
    pub spoiler: bool,
    pub schedule_date: Option<i32>,
    pub effect_id: Option<i64>,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub duration: Option<f64>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub title: Option<String>,
    pub performer: Option<String>,
    pub supports_streaming: bool,
    pub thumb: Option<String>,
    pub workers: Option<usize>,
    pub progress: Option<ProgressCallback>,
}

fn build_reply_to(
    reply_to_message_id: Option<i32>,
    message_thread_id: Option<i32>,
    quote_text: Option<String>,
) -> Option<enums::InputReplyTo> {
    if reply_to_message_id.is_none() && message_thread_id.is_none() {
        return None;
    }
    let reply_id = reply_to_message_id.or(message_thread_id).unwrap_or(0);
    Some(enums::InputReplyTo::InputReplyToMessage(Box::new(
        types::InputReplyToMessage {
            reply_to_msg_id: reply_id,
            top_msg_id: message_thread_id,
            reply_to_peer_id: None,
            quote_text,
            quote_entities: None,
            quote_offset: None,
            monoforum_peer_id: None,
            todo_item_id: None,
            poll_option: None,
            quote_rich: None,
        },
    )))
}

fn extract_sent_message_id(updates: &enums::Updates) -> i32 {
    match updates {
        enums::Updates::UpdateShortSentMessage(m) => m.id,
        enums::Updates::UpdateShortMessage(m) => m.id,
        enums::Updates::UpdateShortChatMessage(m) => m.id,
        enums::Updates::Updates(u) => {
            for upd in &u.updates {
                match upd {
                    enums::Update::UpdateMessageID(id) => return id.id,
                    enums::Update::UpdateNewMessage(m) => {
                        if let enums::Message::Message(msg) = &m.message {
                            return msg.id;
                        }
                    }
                    enums::Update::UpdateNewChannelMessage(m) => {
                        if let enums::Message::Message(msg) = &m.message {
                            return msg.id;
                        }
                    }
                    _ => {}
                }
            }
            0
        }
        enums::Updates::UpdatesCombined(u) => {
            for upd in &u.updates {
                if let enums::Update::UpdateMessageID(id) = upd {
                    return id.id;
                }
            }
            0
        }
        _ => 0,
    }
}

fn extract_sent_message_ids(updates: &enums::Updates) -> Vec<i32> {
    let mut ids = Vec::new();
    match updates {
        enums::Updates::UpdateShortSentMessage(m) => ids.push(m.id),
        enums::Updates::Updates(u) => {
            for upd in &u.updates {
                match upd {
                    enums::Update::UpdateMessageID(id) => ids.push(id.id),
                    enums::Update::UpdateNewMessage(m) => {
                        if let enums::Message::Message(msg) = &m.message {
                            if !ids.contains(&msg.id) {
                                ids.push(msg.id);
                            }
                        }
                    }
                    enums::Update::UpdateNewChannelMessage(m) => {
                        if let enums::Message::Message(msg) = &m.message {
                            if !ids.contains(&msg.id) {
                                ids.push(msg.id);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    ids
}

fn chat_action_to_tl(action: &str) -> enums::SendMessageAction {
    match action.trim().to_ascii_lowercase().as_str() {
        "typing" => enums::SendMessageAction::SendMessageTypingAction,
        "upload_photo" => enums::SendMessageAction::SendMessageUploadPhotoAction(Box::new(
            types::SendMessageUploadPhotoAction { progress: 0 },
        )),
        "record_video" => enums::SendMessageAction::SendMessageRecordVideoAction,
        "upload_video" => enums::SendMessageAction::SendMessageUploadVideoAction(Box::new(
            types::SendMessageUploadVideoAction { progress: 0 },
        )),
        "record_audio" | "record_voice" => enums::SendMessageAction::SendMessageRecordAudioAction,
        "upload_audio" | "upload_voice" => {
            enums::SendMessageAction::SendMessageUploadAudioAction(Box::new(
                types::SendMessageUploadAudioAction { progress: 0 },
            ))
        }
        "upload_document" => enums::SendMessageAction::SendMessageUploadDocumentAction(Box::new(
            types::SendMessageUploadDocumentAction { progress: 0 },
        )),
        "find_location" => enums::SendMessageAction::SendMessageGeoLocationAction,
        "record_video_note" => enums::SendMessageAction::SendMessageRecordRoundAction,
        "upload_video_note" => enums::SendMessageAction::SendMessageUploadRoundAction(Box::new(
            types::SendMessageUploadRoundAction { progress: 0 },
        )),
        "choose_sticker" => enums::SendMessageAction::SendMessageChooseStickerAction,
        "cancel" => enums::SendMessageAction::SendMessageCancelAction,
        _ => enums::SendMessageAction::SendMessageTypingAction,
    }
}

impl TelegramClient {
    /// Sends a text message with optional formatting, reply/topic threading, buttons, schedule, or effect.
    pub async fn send_message_opts(
        &self,
        chat: &PeerRef,
        text: &str,
        opts: SendMessageOptions,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let mode = self.effective_parse_mode(opts.parse_mode.as_deref());
        let (plain, entities) =
            parse_text(text, mode.as_deref()).map_err(GramError::InvalidArgument)?;

        let req = functions::messages::SendMessage {
            no_webpage: opts.disable_web_page_preview,
            silent: opts.silent,
            background: false,
            clear_draft: false,
            noforwards: opts.protect_content,
            update_stickersets_order: false,
            invert_media: opts.invert_media,
            allow_paid_floodskip: false,
            peer,
            reply_to: build_reply_to(
                opts.reply_to_message_id,
                opts.message_thread_id,
                opts.quote_text,
            ),
            message: plain,
            random_id: Self::random_id(),
            reply_markup: opts.reply_markup.map(|m| m.into_tl()),
            entities,
            schedule_date: opts.schedule_date,
            schedule_repeat_period: None,
            send_as: None,
            quick_reply_shortcut: None,
            effect: opts.effect_id,
            allow_paid_stars: None,
            suggested_post: None,
            rich_message: None,
        };

        let resp = self.invoke_typed(&req).await?;
        self.ingest_updates_entities(&resp).await;
        Ok(extract_sent_message_id(&resp))
    }

    /// Edits an existing message's text and/or inline keyboard.
    pub async fn edit_message_text(
        &self,
        chat: &PeerRef,
        message_id: i32,
        text: &str,
        parse_mode: Option<&str>,
        reply_markup: Option<ReplyMarkupInput>,
        disable_web_page_preview: bool,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let mode = self.effective_parse_mode(parse_mode);
        let (plain, entities) =
            parse_text(text, mode.as_deref()).map_err(GramError::InvalidArgument)?;

        let req = functions::messages::EditMessage {
            no_webpage: disable_web_page_preview,
            invert_media: false,
            peer,
            id: message_id,
            message: Some(plain),
            media: None,
            reply_markup: reply_markup.map(|m| m.into_tl()),
            entities,
            schedule_date: None,
            schedule_repeat_period: None,
            quick_reply_shortcut_id: None,
            rich_message: None,
        };
        let resp = self.invoke_typed(&req).await?;
        self.ingest_updates_entities(&resp).await;
        Ok(message_id)
    }

    /// Edits only the inline reply markup of an existing message.
    pub async fn edit_message_reply_markup(
        &self,
        chat: &PeerRef,
        message_id: i32,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let req = functions::messages::EditMessage {
            no_webpage: false,
            invert_media: false,
            peer,
            id: message_id,
            message: None,
            media: None,
            reply_markup: reply_markup.map(|m| m.into_tl()),
            entities: None,
            schedule_date: None,
            schedule_repeat_period: None,
            quick_reply_shortcut_id: None,
            rich_message: None,
        };
        let resp = self.invoke_typed(&req).await?;
        self.ingest_updates_entities(&resp).await;
        Ok(message_id)
    }

    /// Sends a Telegram Rich Message (Markdown or HTML parsed server-side into structured blocks).
    ///
    /// Bots can send rich messages freely; user accounts require Telegram Premium.
    pub async fn send_rich_message(
        &self,
        chat: &PeerRef,
        rich: RichMessageInput,
        opts: SendMessageOptions,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let tl_rich = self.resolve_rich_message_tl(&peer, &rich).await?;
        let req = functions::messages::SendMessage {
            no_webpage: opts.disable_web_page_preview,
            silent: opts.silent,
            background: false,
            clear_draft: false,
            noforwards: opts.protect_content,
            update_stickersets_order: false,
            invert_media: opts.invert_media,
            allow_paid_floodskip: false,
            peer,
            reply_to: build_reply_to(
                opts.reply_to_message_id,
                opts.message_thread_id,
                opts.quote_text,
            ),
            message: String::new(),
            random_id: Self::random_id(),
            reply_markup: opts.reply_markup.map(|m| m.into_tl()),
            entities: None,
            schedule_date: opts.schedule_date,
            schedule_repeat_period: None,
            send_as: None,
            quick_reply_shortcut: None,
            effect: opts.effect_id,
            allow_paid_stars: None,
            suggested_post: None,
            rich_message: Some(tl_rich),
        };

        let resp = self.invoke_typed(&req).await?;
        self.ingest_updates_entities(&resp).await;
        Ok(extract_sent_message_id(&resp))
    }

    /// Resolves `(rich_id, file_id_or_local_path)` entries into TL `InputRichFile` items.
    /// Local files on disk are automatically uploaded via `messages.uploadMedia`.
    pub(crate) async fn resolve_rich_message_tl(
        &self,
        peer: &enums::InputPeer,
        rich: &RichMessageInput,
    ) -> GramResult<enums::InputRichMessage> {
        if let RichMessageInput::Blocks { blocks, rtl, noautolink } = rich {
            return Ok(enums::InputRichMessage::InputRichMessage(Box::new(
                types::InputRichMessage {
                    rtl: *rtl,
                    noautolink: *noautolink,
                    blocks: blocks.iter().map(rich_block_spec_to_tl).collect(),
                    photos: None,
                    documents: None,
                    users: None,
                },
            )));
        }
        let (raw_files, is_md, text, rtl, noautolink) = match rich {
            RichMessageInput::Markdown { text, rtl, noautolink, files } => (files, true, text, *rtl, *noautolink),
            RichMessageInput::Html { text, rtl, noautolink, files } => (files, false, text, *rtl, *noautolink),
            RichMessageInput::Blocks { .. } => unreachable!(),
        };
        let tl_files = if raw_files.is_empty() {
            None
        } else {
            let mut out = Vec::with_capacity(raw_files.len());
            for (rich_id, source) in raw_files {
                let p = Path::new(source);
                if p.exists() {
                    let uploaded = self.upload_via_pool(p, None, None, None).await?;
                    let mime = media::guess_mime_type(&uploaded.file_name);
                    let input_media = if mime.starts_with("image/") && mime != "image/webp" {
                        enums::InputMedia::InputMediaUploadedPhoto(Box::new(
                            types::InputMediaUploadedPhoto {
                                spoiler: false,
                                live_photo: false,
                                file: uploaded.input_file,
                                stickers: None,
                                ttl_seconds: None,
                                video: None,
                            },
                        ))
                    } else {
                        enums::InputMedia::InputMediaUploadedDocument(Box::new(
                            types::InputMediaUploadedDocument {
                                nosound_video: false,
                                force_file: false,
                                spoiler: false,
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
                        ))
                    };
                    let uploaded_media = self
                        .invoke_typed(&functions::messages::UploadMedia {
                            business_connection_id: None,
                            peer: peer.clone(),
                            media: input_media,
                        })
                        .await?;
                    match uploaded_media {
                        enums::MessageMedia::MessageMediaPhoto(mp) => {
                            if let Some(enums::Photo::Photo(ph)) = mp.photo {
                                out.push(enums::InputRichFile::InputRichFilePhoto(Box::new(
                                    types::InputRichFilePhoto {
                                        id: rich_id.clone(),
                                        photo: enums::InputPhoto::InputPhoto(Box::new(
                                            types::InputPhoto {
                                                id: ph.id,
                                                access_hash: ph.access_hash,
                                                file_reference: ph.file_reference,
                                            },
                                        )),
                                    },
                                )));
                            }
                        }
                        enums::MessageMedia::MessageMediaDocument(md) => {
                            if let Some(enums::Document::Document(doc)) = md.document {
                                out.push(enums::InputRichFile::InputRichFileDocument(Box::new(
                                    types::InputRichFileDocument {
                                        id: rich_id.clone(),
                                        document: enums::InputDocument::InputDocument(Box::new(
                                            types::InputDocument {
                                                id: doc.id,
                                                access_hash: doc.access_hash,
                                                file_reference: doc.file_reference,
                                            },
                                        )),
                                    },
                                )));
                            }
                        }
                        _ => {
                            return Err(GramError::Protocol(format!(
                                "Unexpected uploadMedia response for rich file '{rich_id}'"
                            )));
                        }
                    }
                } else {
                    let info = decode_file_id(source)?;
                    if info.kind == "photo" {
                        out.push(enums::InputRichFile::InputRichFilePhoto(Box::new(
                            types::InputRichFilePhoto {
                                id: rich_id.clone(),
                                photo: enums::InputPhoto::InputPhoto(Box::new(types::InputPhoto {
                                    id: info.id,
                                    access_hash: info.access_hash,
                                    file_reference: info.file_reference,
                                })),
                            },
                        )));
                    } else {
                        out.push(enums::InputRichFile::InputRichFileDocument(Box::new(
                            types::InputRichFileDocument {
                                id: rich_id.clone(),
                                document: enums::InputDocument::InputDocument(Box::new(
                                    types::InputDocument {
                                        id: info.id,
                                        access_hash: info.access_hash,
                                        file_reference: info.file_reference,
                                    },
                                )),
                            },
                        )));
                    }
                }
            }
            Some(out)
        };

        Ok(if is_md {
            enums::InputRichMessage::InputRichMessageMarkdown(Box::new(
                types::InputRichMessageMarkdown {
                    rtl,
                    noautolink,
                    markdown: text.clone(),
                    files: tl_files,
                },
            ))
        } else {
            enums::InputRichMessage::InputRichMessageHTML(Box::new(
                types::InputRichMessageHTML {
                    rtl,
                    noautolink,
                    html: text.clone(),
                    files: tl_files,
                },
            ))
        })
    }

    /// Edits an existing message with new Rich Message content (Markdown or HTML).
    pub async fn edit_rich_message(
        &self,
        chat: &PeerRef,
        message_id: i32,
        rich: RichMessageInput,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let tl_rich = self.resolve_rich_message_tl(&peer, &rich).await?;
        let req = functions::messages::EditMessage {
            no_webpage: false,
            invert_media: false,
            peer,
            id: message_id,
            message: None,
            media: None,
            reply_markup: reply_markup.map(|m| m.into_tl()),
            entities: None,
            schedule_date: None,
            schedule_repeat_period: None,
            quick_reply_shortcut_id: None,
            rich_message: Some(tl_rich),
        };
        let resp = self.invoke_typed(&req).await?;
        self.ingest_updates_entities(&resp).await;
        Ok(message_id)
    }

    /// Streams an incremental Rich Message draft (e.g. live AI response generation).
    pub async fn send_rich_message_draft(
        &self,
        chat: &PeerRef,
        random_id: i64,
        rich: RichMessageInput,
        can_stop: bool,
        keep_on_stop: bool,
        message_thread_id: Option<i32>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let tl_rich = self.resolve_rich_message_tl(&peer, &rich).await?;
        let action = enums::SendMessageAction::InputSendMessageRichMessageDraftAction(Box::new(
            types::InputSendMessageRichMessageDraftAction {
                can_stop,
                keep_on_stop,
                random_id,
                rich_message: tl_rich,
            },
        ));
        self.invoke_typed(&functions::messages::SetTyping {
            peer,
            top_msg_id: message_thread_id,
            action,
        })
        .await
    }

    /// Sends an ephemeral message visible only to `receiver` inside `chat` (supports plain text or Rich Messages).
    #[allow(clippy::too_many_arguments)]
    pub async fn send_ephemeral_message(
        &self,
        chat: &PeerRef,
        receiver: &PeerRef,
        text: Option<&str>,
        parse_mode: Option<&str>,
        rich: Option<RichMessageInput>,
        reply_to_message_id: Option<i32>,
        reply_markup: Option<ReplyMarkupInput>,
        protect_content: bool,
        invert_media: bool,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let receiver_id = self.resolve_input_user(receiver).await?;
        let (msg_text, entities, tl_rich) = if let Some(r) = rich {
            (String::new(), None, Some(self.resolve_rich_message_tl(&peer, &r).await?))
        } else {
            let mode = self.effective_parse_mode(parse_mode);
            let (plain, ents) =
                parse_text(text.unwrap_or(""), mode.as_deref()).map_err(GramError::InvalidArgument)?;
            (plain, ents, None)
        };
        let req = functions::ephemeral::SendMessage {
            invert_media,
            welcome: false,
            anchor: false,
            noforwards: protect_content,
            peer: Some(peer),
            receiver_id,
            query_id: None,
            message: msg_text,
            entities,
            media: None,
            reply_markup: reply_markup.map(|m| m.into_tl()),
            rich_message: tl_rich,
            random_id: Self::random_id(),
            reply_to: build_reply_to(reply_to_message_id, None, None),
        };
        let resp = self.invoke_typed(&req).await?;
        self.ingest_updates_entities(&resp).await;
        Ok(extract_sent_message_id(&resp))
    }

    /// Edits an ephemeral message visible only to `receiver` inside `chat` (supports plain text or Rich Messages).
    #[allow(clippy::too_many_arguments)]
    pub async fn edit_ephemeral_message(
        &self,
        chat: &PeerRef,
        receiver: &PeerRef,
        message_id: i32,
        text: Option<&str>,
        parse_mode: Option<&str>,
        rich: Option<RichMessageInput>,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let receiver_id = self.resolve_input_user(receiver).await?;
        let (msg_text, entities, tl_rich) = if let Some(r) = rich {
            (None, None, Some(self.resolve_rich_message_tl(&peer, &r).await?))
        } else if let Some(t) = text {
            let mode = self.effective_parse_mode(parse_mode);
            let (plain, ents) =
                parse_text(t, mode.as_deref()).map_err(GramError::InvalidArgument)?;
            (Some(plain), ents, None)
        } else {
            (None, None, None)
        };
        let req = functions::ephemeral::EditMessage {
            invert_media: false,
            welcome: false,
            peer: Some(peer),
            receiver_id,
            id: message_id,
            message: msg_text,
            media: None,
            entities,
            reply_markup: reply_markup.map(|m| m.into_tl()),
            rich_message: tl_rich,
        };
        let resp = self.invoke_typed(&req).await?;
        self.ingest_updates_entities(&resp).await;
        Ok(message_id)
    }

    /// Edits an inline bot message with Rich Message content (Markdown or HTML).
    pub async fn edit_inline_rich_message(
        &self,
        inline_message_id: &[u8],
        rich: RichMessageInput,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<bool> {
        let id = <enums::InputBotInlineMessageID as gramrs_tl::Deserializable>::from_bytes(inline_message_id)
            .map_err(|e| GramError::InvalidArgument(format!("invalid inline_message_id: {e}")))?;
        let tl_rich = self
            .resolve_rich_message_tl(&enums::InputPeer::InputPeerSelf, &rich)
            .await?;
        self.invoke_typed(&functions::messages::EditInlineBotMessage {
            no_webpage: false,
            invert_media: false,
            id,
            message: None,
            media: None,
            reply_markup: reply_markup.map(|m| m.into_tl()),
            entities: None,
            rich_message: Some(tl_rich),
        })
        .await
    }

    /// Deletes one or more messages in a private chat, group, supergroup, or channel.
    pub async fn delete_messages(
        &self,
        chat: &PeerRef,
        message_ids: Vec<i32>,
        revoke: bool,
    ) -> GramResult<i32> {
        if message_ids.is_empty() {
            return Ok(0);
        }
        let peer = self.resolve_peer_ref(chat).await?;
        match peer {
            enums::InputPeer::InputPeerChannel(ch) => {
                let req = functions::channels::DeleteMessages {
                    channel: enums::InputChannel::InputChannel(Box::new(types::InputChannel {
                        channel_id: ch.channel_id,
                        access_hash: ch.access_hash,
                    })),
                    id: message_ids,
                };
                let enums::messages::AffectedMessages::AffectedMessages(aff) =
                    self.invoke_typed(&req).await?;
                Ok(aff.pts_count)
            }
            _ => {
                let req = functions::messages::DeleteMessages {
                    revoke,
                    id: message_ids,
                };
                let enums::messages::AffectedMessages::AffectedMessages(aff) =
                    self.invoke_typed(&req).await?;
                Ok(aff.pts_count)
            }
        }
    }

    /// Forwards one or more messages between chats (set `drop_author = true` to copy without attribution).
    #[allow(clippy::too_many_arguments)]
    pub async fn forward_messages(
        &self,
        to_chat: &PeerRef,
        from_chat: &PeerRef,
        message_ids: Vec<i32>,
        silent: bool,
        drop_author: bool,
        drop_media_captions: bool,
        protect_content: bool,
        message_thread_id: Option<i32>,
    ) -> GramResult<Vec<i32>> {
        if message_ids.is_empty() {
            return Ok(Vec::new());
        }
        let to_peer = self.resolve_peer_ref(to_chat).await?;
        let from_peer = self.resolve_peer_ref(from_chat).await?;
        let random_id: Vec<i64> = message_ids.iter().map(|_| Self::random_id()).collect();

        let req = functions::messages::ForwardMessages {
            silent,
            background: false,
            with_my_score: false,
            drop_author,
            drop_media_captions,
            noforwards: protect_content,
            allow_paid_floodskip: false,
            from_ephemeral: false,
            from_peer,
            id: message_ids,
            random_id,
            to_peer,
            top_msg_id: message_thread_id,
            reply_to: None,
            schedule_date: None,
            schedule_repeat_period: None,
            send_as: None,
            quick_reply_shortcut: None,
            effect: None,
            video_timestamp: None,
            allow_paid_stars: None,
            suggested_post: None,
        };
        let resp = self.invoke_typed(&req).await?;
        self.ingest_updates_entities(&resp).await;
        Ok(extract_sent_message_ids(&resp))
    }

    /// Copies a single message without forward header attribution (`drop_author = true`).
    pub async fn copy_message(
        &self,
        to_chat: &PeerRef,
        from_chat: &PeerRef,
        message_id: i32,
        silent: bool,
        protect_content: bool,
        message_thread_id: Option<i32>,
    ) -> GramResult<i32> {
        let ids = self
            .forward_messages(
                to_chat,
                from_chat,
                vec![message_id],
                silent,
                true,
                false,
                protect_content,
                message_thread_id,
            )
            .await?;
        Ok(ids.into_iter().next().unwrap_or(0))
    }

    /// Fetches specific messages by ID from any chat or channel.
    pub async fn get_messages(
        &self,
        chat: &PeerRef,
        message_ids: Vec<i32>,
    ) -> GramResult<Vec<IncomingMessage>> {
        if message_ids.is_empty() {
            return Ok(Vec::new());
        }
        let peer = self.resolve_peer_ref(chat).await?;
        let ids: Vec<enums::InputMessage> = message_ids
            .into_iter()
            .map(|id| enums::InputMessage::InputMessageID(Box::new(types::InputMessageID { id })))
            .collect();

        let resp = match peer {
            enums::InputPeer::InputPeerChannel(ch) => {
                self.invoke_typed(&functions::channels::GetMessages {
                    channel: enums::InputChannel::InputChannel(Box::new(types::InputChannel {
                        channel_id: ch.channel_id,
                        access_hash: ch.access_hash,
                    })),
                    id: ids,
                })
                .await?
            }
            _ => {
                self.invoke_typed(&functions::messages::GetMessages { id: ids })
                    .await?
            }
        };

        self.decode_messages_response(resp).await
    }

    /// Fetches message history from a chat.
    pub async fn get_chat_history(
        &self,
        chat: &PeerRef,
        limit: i32,
        offset_id: i32,
        offset_date: i32,
        max_id: i32,
        min_id: i32,
    ) -> GramResult<Vec<IncomingMessage>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let req = functions::messages::GetHistory {
            peer,
            offset_id,
            offset_date,
            add_offset: 0,
            limit: limit.clamp(1, 100),
            max_id,
            min_id,
            hash: 0,
        };
        let resp = self.invoke_typed(&req).await?;
        self.decode_messages_response(resp).await
    }

    /// Searches messages within a specific chat.
    pub async fn search_messages(
        &self,
        chat: &PeerRef,
        query: &str,
        limit: i32,
        offset_id: i32,
        from_user: Option<&PeerRef>,
    ) -> GramResult<Vec<IncomingMessage>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let from_id = match from_user {
            Some(u) => Some(self.resolve_peer_ref(u).await?),
            None => None,
        };
        let req = functions::messages::Search {
            peer,
            q: query.to_string(),
            from_id,
            saved_peer_id: None,
            saved_reaction: None,
            top_msg_id: None,
            filter: enums::MessagesFilter::InputMessagesFilterEmpty,
            min_date: 0,
            max_date: 0,
            offset_id,
            add_offset: 0,
            limit: limit.clamp(1, 100),
            max_id: 0,
            min_id: 0,
            hash: 0,
        };
        let resp = self.invoke_typed(&req).await?;
        self.decode_messages_response(resp).await
    }

    /// Searches messages globally across all chats.
    pub async fn search_global(
        &self,
        query: &str,
        limit: i32,
    ) -> GramResult<Vec<IncomingMessage>> {
        let req = functions::messages::SearchGlobal {
            broadcasts_only: false,
            groups_only: false,
            users_only: false,
            folder_id: None,
            community: None,
            q: query.to_string(),
            filter: enums::MessagesFilter::InputMessagesFilterEmpty,
            min_date: 0,
            max_date: 0,
            offset_rate: 0,
            offset_peer: enums::InputPeer::InputPeerEmpty,
            offset_id: 0,
            limit: limit.clamp(1, 100),
        };
        let resp = self.invoke_typed(&req).await?;
        self.decode_messages_response(resp).await
    }

    async fn decode_messages_response(
        &self,
        resp: enums::messages::Messages,
    ) -> GramResult<Vec<IncomingMessage>> {
        let (raw_msgs, users, chats) = match resp {
            enums::messages::Messages::Messages(m) => (m.messages, m.users, m.chats),
            enums::messages::Messages::MessagesSlice(m) => (m.messages, m.users, m.chats),
            enums::messages::Messages::ChannelMessages(m) => (m.messages, m.users, m.chats),
            enums::messages::Messages::MessagesNotModified(_) => return Ok(Vec::new()),
        };
        self.cache_users_and_chats(&users, &chats).await;
        let peers = self.get_conn().await?.session_snapshot().await.peers;
        let mut out = Vec::with_capacity(raw_msgs.len());
        for m in &raw_msgs {
            match m {
                enums::Message::Message(msg) => out.push(message_from_tl(msg, &peers)),
                enums::Message::MessageService(s) => out.push(service_message_from_tl(s, &peers)),
                enums::Message::MessageEmpty(_) => {}
            }
        }
        Ok(out)
    }

    /// Marks chat history as read up to `max_id`.
    pub async fn read_chat_history(&self, chat: &PeerRef, max_id: i32) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        match peer {
            enums::InputPeer::InputPeerChannel(ch) => {
                self.invoke_typed(&functions::channels::ReadHistory {
                    channel: enums::InputChannel::InputChannel(Box::new(types::InputChannel {
                        channel_id: ch.channel_id,
                        access_hash: ch.access_hash,
                    })),
                    max_id,
                })
                .await
            }
            other => {
                let _ = self
                    .invoke_typed(&functions::messages::ReadHistory {
                        peer: other,
                        max_id,
                    })
                    .await?;
                Ok(true)
            }
        }
    }

    /// Pins a message in a chat.
    pub async fn pin_chat_message(
        &self,
        chat: &PeerRef,
        message_id: i32,
        disable_notification: bool,
        both_sides: bool,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let _ = self
            .invoke_typed(&functions::messages::UpdatePinnedMessage {
                silent: disable_notification,
                unpin: false,
                pm_oneside: !both_sides,
                peer,
                id: message_id,
            })
            .await?;
        Ok(true)
    }

    /// Unpins a specific message in a chat.
    pub async fn unpin_chat_message(&self, chat: &PeerRef, message_id: i32) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let _ = self
            .invoke_typed(&functions::messages::UpdatePinnedMessage {
                silent: true,
                unpin: true,
                pm_oneside: false,
                peer,
                id: message_id,
            })
            .await?;
        Ok(true)
    }

    /// Unpins all pinned messages in a chat (or specific forum topic).
    pub async fn unpin_all_chat_messages(
        &self,
        chat: &PeerRef,
        message_thread_id: Option<i32>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let _ = self
            .invoke_typed(&functions::messages::UnpinAllMessages {
                peer,
                top_msg_id: message_thread_id,
                saved_peer_id: None,
            })
            .await?;
        Ok(true)
    }

    /// Sends a chat action (`typing`, `upload_photo`, `upload_document`, `record_video`, `cancel`, etc.).
    pub async fn send_chat_action(
        &self,
        chat: &PeerRef,
        action: &str,
        message_thread_id: Option<i32>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        self.invoke_typed(&functions::messages::SetTyping {
            peer,
            top_msg_id: message_thread_id,
            action: chat_action_to_tl(action),
        })
        .await
    }

    /// Sends or removes emoji / custom-emoji reactions on a message (pass empty vec to remove).
    pub async fn send_reaction(
        &self,
        chat: &PeerRef,
        message_id: i32,
        reactions: Vec<ReactionInput>,
        big: bool,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let tl_reactions = if reactions.is_empty() {
            None
        } else {
            Some(reactions.iter().map(|r| r.into_tl()).collect())
        };
        let _ = self
            .invoke_typed(&functions::messages::SendReaction {
                big,
                add_to_recent: false,
                peer,
                msg_id: message_id,
                reaction: tl_reactions,
            })
            .await?;
        Ok(true)
    }

    /// Sends a poll or quiz.
    #[allow(clippy::too_many_arguments)]
    pub async fn send_poll(
        &self,
        chat: &PeerRef,
        question: &str,
        options: Vec<String>,
        is_anonymous: bool,
        is_quiz: bool,
        allows_multiple_answers: bool,
        correct_option_id: Option<usize>,
        explanation: Option<String>,
        close_period: Option<i32>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<i32> {
        let answers: Vec<enums::PollAnswer> = options
            .into_iter()
            .enumerate()
            .map(|(i, opt)| {
                enums::PollAnswer::PollAnswer(Box::new(types::PollAnswer {
                    text: enums::TextWithEntities::TextWithEntities(Box::new(
                        types::TextWithEntities {
                            text: opt,
                            entities: Vec::new(),
                        },
                    )),
                    option: vec![i as u8],
                    media: None,
                    added_by: None,
                    date: None,
                }))
            })
            .collect();

        let poll = enums::Poll::Poll(Box::new(types::Poll {
            id: Self::random_id(),
            closed: false,
            public_voters: !is_anonymous,
            multiple_choice: allows_multiple_answers,
            quiz: is_quiz,
            open_answers: false,
            revoting_disabled: false,
            shuffle_answers: false,
            hide_results_until_close: false,
            creator: false,
            subscribers_only: false,
            question: enums::TextWithEntities::TextWithEntities(Box::new(
                types::TextWithEntities {
                    text: question.to_string(),
                    entities: Vec::new(),
                },
            )),
            answers,
            close_period,
            close_date: None,
            countries_iso2: None,
            hash: 0,
        }));

        let correct_answers = correct_option_id.map(|i| vec![i as i32]);
        let media = enums::InputMedia::InputMediaPoll(Box::new(types::InputMediaPoll {
            poll,
            correct_answers,
            attached_media: None,
            solution: explanation,
            solution_entities: None,
            solution_media: None,
        }));

        self.send_tl_media(
            chat,
            media,
            SendMediaOptions {
                reply_to_message_id,
                message_thread_id,
                reply_markup,
                ..Default::default()
            },
        )
        .await
    }

    /// Votes in a poll by option indices (e.g. `vec![0]`).
    pub async fn vote_poll(
        &self,
        chat: &PeerRef,
        message_id: i32,
        options: Vec<u8>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let opts: Vec<Vec<u8>> = options.into_iter().map(|i| vec![i]).collect();
        let _ = self
            .invoke_typed(&functions::messages::SendVote {
                peer,
                msg_id: message_id,
                options: opts,
            })
            .await?;
        Ok(true)
    }

    /// Sends a geographic location pin.
    pub async fn send_location(
        &self,
        chat: &PeerRef,
        latitude: f64,
        longitude: f64,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<i32> {
        let media = enums::InputMedia::InputMediaGeoPoint(Box::new(types::InputMediaGeoPoint {
            geo_point: enums::InputGeoPoint::InputGeoPoint(Box::new(types::InputGeoPoint {
                lat: latitude,
                long: longitude,
                accuracy_radius: None,
            })),
        }));
        self.send_tl_media(
            chat,
            media,
            SendMediaOptions {
                reply_to_message_id,
                message_thread_id,
                reply_markup,
                ..Default::default()
            },
        )
        .await
    }

    /// Sends a venue card.
    #[allow(clippy::too_many_arguments)]
    pub async fn send_venue(
        &self,
        chat: &PeerRef,
        latitude: f64,
        longitude: f64,
        title: &str,
        address: &str,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<i32> {
        let media = enums::InputMedia::InputMediaVenue(Box::new(types::InputMediaVenue {
            geo_point: enums::InputGeoPoint::InputGeoPoint(Box::new(types::InputGeoPoint {
                lat: latitude,
                long: longitude,
                accuracy_radius: None,
            })),
            title: title.to_string(),
            address: address.to_string(),
            provider: String::new(),
            venue_id: String::new(),
            venue_type: String::new(),
        }));
        self.send_tl_media(
            chat,
            media,
            SendMediaOptions {
                reply_to_message_id,
                message_thread_id,
                reply_markup,
                ..Default::default()
            },
        )
        .await
    }

    /// Sends a phone contact card.
    #[allow(clippy::too_many_arguments)]
    pub async fn send_contact(
        &self,
        chat: &PeerRef,
        phone_number: &str,
        first_name: &str,
        last_name: Option<&str>,
        vcard: Option<&str>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<i32> {
        let media = enums::InputMedia::InputMediaContact(Box::new(types::InputMediaContact {
            phone_number: phone_number.to_string(),
            first_name: first_name.to_string(),
            last_name: last_name.unwrap_or("").to_string(),
            vcard: vcard.unwrap_or("").to_string(),
        }));
        self.send_tl_media(
            chat,
            media,
            SendMediaOptions {
                reply_to_message_id,
                message_thread_id,
                reply_markup,
                ..Default::default()
            },
        )
        .await
    }

    /// Sends an animated dice/dart/basketball/football/slot/bowling emoji.
    pub async fn send_dice(
        &self,
        chat: &PeerRef,
        emoji: &str,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<ReplyMarkupInput>,
    ) -> GramResult<i32> {
        let media = enums::InputMedia::InputMediaDice(Box::new(types::InputMediaDice {
            emoticon: emoji.to_string(),
        }));
        self.send_tl_media(
            chat,
            media,
            SendMediaOptions {
                reply_to_message_id,
                message_thread_id,
                reply_markup,
                ..Default::default()
            },
        )
        .await
    }

    /// Sends a cached media item directly using a GramRs `file_id` (zero re-upload!).
    pub async fn send_cached_media(
        &self,
        chat: &PeerRef,
        file_id: &str,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        let info = decode_file_id(file_id)?;
        let tl_media = info.to_input_media(opts.spoiler);
        self.send_tl_media(chat, tl_media, opts).await
    }

    /// Sends a photo from a local path or `file_id`.
    pub async fn send_photo(
        &self,
        chat: &PeerRef,
        source: &str,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        let tl_media = if Path::new(source).exists() {
            let uploaded = self
                .upload_via_pool(
                    Path::new(source),
                    opts.file_name.as_deref(),
                    opts.workers,
                    opts.progress.clone(),
                )
                .await?;
            enums::InputMedia::InputMediaUploadedPhoto(Box::new(types::InputMediaUploadedPhoto {
                spoiler: opts.spoiler,
                live_photo: false,
                file: uploaded.input_file,
                stickers: None,
                ttl_seconds: None,
                video: None,
            }))
        } else {
            decode_file_id(source)?.to_input_media(opts.spoiler)
        };
        self.send_tl_media(chat, tl_media, opts).await
    }

    /// Sends a document/file from a local path or `file_id`.
    pub async fn send_document(
        &self,
        chat: &PeerRef,
        source: &str,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        let tl_media = if Path::new(source).exists() {
            let path = Path::new(source);
            let uploaded = self
                .upload_via_pool(
                    path,
                    opts.file_name.as_deref(),
                    opts.workers,
                    opts.progress.clone(),
                )
                .await?;
            let mime = opts
                .mime_type
                .clone()
                .unwrap_or_else(|| media::guess_mime_type(&uploaded.file_name).to_string());
            let thumb_file = if let Some(ref tp) = opts.thumb {
                let p = Path::new(tp);
                if p.exists() {
                    Some(self.upload_via_pool(p, None, Some(1), None).await?.input_file)
                } else {
                    None
                }
            } else {
                None
            };
            enums::InputMedia::InputMediaUploadedDocument(Box::new(
                types::InputMediaUploadedDocument {
                    nosound_video: false,
                    force_file: true,
                    spoiler: opts.spoiler,
                    file: uploaded.input_file,
                    thumb: thumb_file,
                    mime_type: mime,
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
            ))
        } else {
            decode_file_id(source)?.to_input_media(opts.spoiler)
        };
        self.send_tl_media(chat, tl_media, opts).await
    }

    /// Sends a video from a local path or `file_id`.
    pub async fn send_video(
        &self,
        chat: &PeerRef,
        source: &str,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        self.send_typed_document_media(chat, source, "video", opts)
            .await
    }

    /// Sends an audio track from a local path or `file_id`.
    pub async fn send_audio(
        &self,
        chat: &PeerRef,
        source: &str,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        self.send_typed_document_media(chat, source, "audio", opts)
            .await
    }

    /// Sends a voice note (`.ogg`/Opus) from a local path or `file_id`.
    pub async fn send_voice(
        &self,
        chat: &PeerRef,
        source: &str,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        self.send_typed_document_media(chat, source, "voice", opts)
            .await
    }

    /// Sends a round video note from a local path or `file_id`.
    pub async fn send_video_note(
        &self,
        chat: &PeerRef,
        source: &str,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        self.send_typed_document_media(chat, source, "video_note", opts)
            .await
    }

    /// Sends an animation/GIF from a local path or `file_id`.
    pub async fn send_animation(
        &self,
        chat: &PeerRef,
        source: &str,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        self.send_typed_document_media(chat, source, "animation", opts)
            .await
    }

    /// Sends a sticker (`.webp`/`.tgs`/`.webm`) from a local path or `file_id`.
    pub async fn send_sticker(
        &self,
        chat: &PeerRef,
        source: &str,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        self.send_typed_document_media(chat, source, "sticker", opts)
            .await
    }

    async fn send_typed_document_media(
        &self,
        chat: &PeerRef,
        source: &str,
        kind: &str,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        let tl_media = if Path::new(source).exists() {
            let path = Path::new(source);
            let uploaded = self
                .upload_via_pool(
                    path,
                    opts.file_name.as_deref(),
                    opts.workers,
                    opts.progress.clone(),
                )
                .await?;
            let mime = opts.mime_type.clone().unwrap_or_else(|| match kind {
                "video" | "video_note" | "animation" => "video/mp4".to_string(),
                "voice" => "audio/ogg".to_string(),
                "audio" => "audio/mpeg".to_string(),
                "sticker" => "image/webp".to_string(),
                _ => media::guess_mime_type(&uploaded.file_name).to_string(),
            });

            let mut attributes = vec![enums::DocumentAttribute::DocumentAttributeFilename(
                Box::new(types::DocumentAttributeFilename {
                    file_name: uploaded.file_name,
                }),
            )];
            match kind {
                "video" | "video_note" => {
                    attributes.push(enums::DocumentAttribute::DocumentAttributeVideo(Box::new(
                        types::DocumentAttributeVideo {
                            round_message: kind == "video_note",
                            supports_streaming: opts.supports_streaming || kind == "video",
                            nosound: false,
                            duration: opts.duration.unwrap_or(0.0),
                            w: opts.width.unwrap_or(0),
                            h: opts.height.unwrap_or(0),
                            preload_prefix_size: None,
                            video_start_ts: None,
                            video_codec: None,
                        },
                    )));
                }
                "animation" => {
                    attributes.push(enums::DocumentAttribute::DocumentAttributeAnimated);
                    attributes.push(enums::DocumentAttribute::DocumentAttributeVideo(Box::new(
                        types::DocumentAttributeVideo {
                            round_message: false,
                            supports_streaming: true,
                            nosound: true,
                            duration: opts.duration.unwrap_or(0.0),
                            w: opts.width.unwrap_or(0),
                            h: opts.height.unwrap_or(0),
                            preload_prefix_size: None,
                            video_start_ts: None,
                            video_codec: None,
                        },
                    )));
                }
                "audio" | "voice" => {
                    attributes.push(enums::DocumentAttribute::DocumentAttributeAudio(Box::new(
                        types::DocumentAttributeAudio {
                            voice: kind == "voice",
                            duration: opts.duration.unwrap_or(0.0) as i32,
                            title: opts.title.clone(),
                            performer: opts.performer.clone(),
                            waveform: None,
                        },
                    )));
                }
                "sticker" => {
                    attributes.push(enums::DocumentAttribute::DocumentAttributeSticker(
                        Box::new(types::DocumentAttributeSticker {
                            mask: false,
                            alt: String::new(),
                            stickerset: enums::InputStickerSet::InputStickerSetEmpty,
                            mask_coords: None,
                        }),
                    ));
                }
                _ => {}
            }

            let thumb_file = if let Some(ref tp) = opts.thumb {
                let p = Path::new(tp);
                if p.exists() {
                    Some(self.upload_via_pool(p, None, Some(1), None).await?.input_file)
                } else {
                    None
                }
            } else {
                None
            };
            enums::InputMedia::InputMediaUploadedDocument(Box::new(
                types::InputMediaUploadedDocument {
                    nosound_video: kind == "animation",
                    force_file: false,
                    spoiler: opts.spoiler,
                    file: uploaded.input_file,
                    thumb: thumb_file,
                    mime_type: mime,
                    attributes,
                    stickers: None,
                    video_cover: None,
                    video_timestamp: None,
                    ttl_seconds: None,
                },
            ))
        } else {
            decode_file_id(source)?.to_input_media(opts.spoiler)
        };
        self.send_tl_media(chat, tl_media, opts).await
    }

    async fn send_tl_media(
        &self,
        chat: &PeerRef,
        media: enums::InputMedia,
        opts: SendMediaOptions,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let mode = self.effective_parse_mode(opts.parse_mode.as_deref());
        let (caption, entities) = match opts.caption.as_deref() {
            Some(c) if !c.is_empty() => {
                parse_text(c, mode.as_deref()).map_err(GramError::InvalidArgument)?
            }
            _ => (String::new(), None),
        };

        let req = functions::messages::SendMedia {
            silent: opts.silent,
            background: false,
            clear_draft: false,
            noforwards: opts.protect_content,
            update_stickersets_order: false,
            invert_media: false,
            allow_paid_floodskip: false,
            peer,
            reply_to: build_reply_to(opts.reply_to_message_id, opts.message_thread_id, None),
            media,
            message: caption,
            random_id: Self::random_id(),
            reply_markup: opts.reply_markup.map(|m| m.into_tl()),
            entities,
            schedule_date: opts.schedule_date,
            schedule_repeat_period: None,
            send_as: None,
            quick_reply_shortcut: None,
            effect: opts.effect_id,
            allow_paid_stars: None,
            suggested_post: None,
        };
        let resp = self.invoke_typed(&req).await?;
        self.ingest_updates_entities(&resp).await;
        Ok(extract_sent_message_id(&resp))
    }

    /// Sends a grouped media album (`messages.sendMultiMedia`) of 2..=10 items.
    pub async fn send_media_group(
        &self,
        chat: &PeerRef,
        items: Vec<InputAlbumItem>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        silent: bool,
    ) -> GramResult<Vec<i32>> {
        if items.is_empty() {
            return Ok(Vec::new());
        }
        let peer = self.resolve_peer_ref(chat).await?;
        let mut multi_media = Vec::with_capacity(items.len());

        for item in items {
            let tl_media = if Path::new(&item.source).exists() {
                let p = Path::new(&item.source);
                let uploaded = self.upload_via_pool(p, None, None, None).await?;
                if item.kind.eq_ignore_ascii_case("photo") {
                    enums::InputMedia::InputMediaUploadedPhoto(Box::new(
                        types::InputMediaUploadedPhoto {
                            spoiler: false,
                            live_photo: false,
                            file: uploaded.input_file,
                            stickers: None,
                            ttl_seconds: None,
                            video: None,
                        },
                    ))
                } else {
                    let mime = media::guess_mime_type(&uploaded.file_name).to_string();
                    enums::InputMedia::InputMediaUploadedDocument(Box::new(
                        types::InputMediaUploadedDocument {
                            nosound_video: false,
                            force_file: false,
                            spoiler: false,
                            file: uploaded.input_file,
                            thumb: None,
                            mime_type: mime,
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
                    ))
                }
            } else {
                decode_file_id(&item.source)?.to_input_media(false)
            };

            let mode = self.effective_parse_mode(item.parse_mode.as_deref());
            let (msg_text, entities) = match item.caption.as_deref() {
                Some(c) if !c.is_empty() => {
                    parse_text(c, mode.as_deref()).map_err(GramError::InvalidArgument)?
                }
                _ => (String::new(), None),
            };
            multi_media.push(enums::InputSingleMedia::InputSingleMedia(Box::new(
                types::InputSingleMedia {
                    media: tl_media,
                    random_id: Self::random_id(),
                    message: msg_text,
                    entities,
                },
            )));
        }

        let req = functions::messages::SendMultiMedia {
            silent,
            background: false,
            clear_draft: false,
            noforwards: false,
            update_stickersets_order: false,
            invert_media: false,
            allow_paid_floodskip: false,
            peer,
            reply_to: build_reply_to(reply_to_message_id, message_thread_id, None),
            multi_media,
            schedule_date: None,
            send_as: None,
            quick_reply_shortcut: None,
            effect: None,
            allow_paid_stars: None,
        };
        let resp = self.invoke_typed(&req).await?;
        self.ingest_updates_entities(&resp).await;
        Ok(extract_sent_message_ids(&resp))
    }

    /// Sends a prompt message and awaits a matching reply (or callback) from `chat` via Rust `WaiterRegistry`.
    #[allow(clippy::too_many_arguments)]
    pub async fn ask(
        &self,
        chat: &PeerRef,
        text: &str,
        timeout_secs: u64,
        filter: Option<FilterExpr>,
        user_id: Option<i64>,
        reply_markup: Option<ReplyMarkupInput>,
        parse_mode: Option<String>,
    ) -> GramResult<IncomingEvent> {
        let peer = self.resolve_peer_ref(chat).await?;
        let marked_chat_id = match &peer {
            enums::InputPeer::InputPeerSelf => self.self_id(),
            enums::InputPeer::InputPeerUser(u) => u.user_id,
            enums::InputPeer::InputPeerChat(c) => -c.chat_id,
            enums::InputPeer::InputPeerChannel(ch) => -1_000_000_000_000 - ch.channel_id,
            _ => 0,
        };

        let _ = self
            .send_message_opts(
                chat,
                text,
                SendMessageOptions {
                    parse_mode,
                    reply_markup,
                    ..Default::default()
                },
            )
            .await?;

        self.waiters()
            .wait_for(
                WaiterSpec {
                    chat_id: if marked_chat_id != 0 {
                        Some(marked_chat_id)
                    } else {
                        None
                    },
                    user_id,
                    kind: WaiterKind::MessageOrCallback,
                    filter,
                    exclusive: true,
                },
                Duration::from_secs(timeout_secs),
            )
            .await
    }
}
