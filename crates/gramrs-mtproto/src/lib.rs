pub mod account;
pub mod auth;
pub mod bots;
pub mod calls;
pub mod chats;
pub mod client;
pub mod connection;
pub mod dc;
pub mod errors;
pub mod extras;
pub mod file_id;
pub mod filters;
pub mod flood;
pub mod formatting;
pub mod media;
pub mod messages;
pub mod mtproto;
pub mod payments;
pub mod session;
pub mod stories;
pub mod tl;
pub mod transport;
pub mod types;
pub mod updates;
pub mod users;
pub mod v4_complete;
pub mod waiter;

pub use calls::GroupCallRef;
pub use client::TelegramClient;
pub use gramrs_tl::enums::MessageEntity;
pub use connection::{Connection, RpcErrorInfo};
pub use errors::{GramError, GramResult, MigrateKind, RpcError};
pub use file_id::{decode_file_id, encode_file_id, encode_file_unique_id};
pub use filters::{match_command, FilterExpr, FilterOutcome};
pub use flood::FloodController;
pub use formatting::{
    parse_default, parse_html, parse_markdown, parse_text, unparse_html, unparse_markdown,
    ParseMode,
};
pub use media::{
    MediaInfo, ProgressCallback, UploadedFile, DEFAULT_MEDIA_CONNS, DEFAULT_WORKERS,
    DOWNLOAD_CHUNK_SIZE, MAX_MEDIA_CONNS, MAX_WORKERS, UPLOAD_PART_SIZE,
};
pub use messages::{RichMessageInput, SendMediaOptions, SendMessageOptions};
pub use types::{RichBlockData, RichBlockSpec, RichListItemData, RichListItemSpec, RichMessageData, StoppedMessageGenerationUpdate};
pub use session::{b64url_decode, b64url_encode, PeerEntry, PeerKind, SessionData, SessionLock};
pub use transport::{IntermediateTransport, ProxyConfig, ProxyKind};
pub use types::{
    BotCommandInfo, ChatInfo, ChatMemberInfo, ChatPermissions, ChatPrivileges, DialogInfo,
    ForumTopicInfo, IncomingCallbackQuery, IncomingChatJoinRequest, IncomingChatMemberUpdated,
    IncomingChosenInlineResult, IncomingEvent, IncomingInlineQuery, IncomingMessage,
    IncomingMessageReaction, InlineButtonSpec, InlineResultArticleSpec, InputAlbumItem,
    InviteLinkInfo, PeerRef, PollInfo, PollOptionInfo, QrLoginToken, ReactionInput,
    ReplyButtonSpec, ReplyMarkupInput, SentCodeInfo, UserInfo,
    AdminLogEventInfo, AuthorizationInfo, AvailableEffectInfo, BirthdayInfo, BoostInfo,
    BoostsStatusInfo, BotInfoResult, BusinessChatLinkInfo, BusinessConnectionInfo,
    ChatlistInviteInfo, DialogFilterInfo, EmojiStatusInfo, FoundContactsInfo, GiftCodeInfo,
    InlineBotResultItem, InlineBotResultsInfo, MessageViewsInfo, MyBoostInfo, PhotoInfo,
    QuickReplyInfo, ReadParticipantInfo, SavedStarGiftInfo, ShippingOptionInput, StarGiftInfo,
    StarsBalanceInfo, StarsTransactionInfo, StickerSetInfo, StoryAlbumInfo, StoryInfo,
    TranscribedAudioInfo,
    IncomingPreCheckoutQuery, IncomingShippingQuery, IncomingDeletedBusinessMessages,
    IncomingChatBoost, PrivacyRuleInfo, GlobalPrivacySettingsInfo, ChatInviteImporterInfo,
    StoryViewInfo, StarGiftCollectionInfo, PaymentFormInfo, UploadedFileInfo,
};
pub use updates::{UpdateExtractionResult, UpdateState};
pub use waiter::{WaiterKind, WaiterRegistry, WaiterSpec};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_error_classification() {
        let e = GramError::from_rpc(420, "FLOOD_WAIT_37".to_string(), "messages.sendMessage");
        assert!(matches!(e, GramError::FloodWait { seconds: 37, .. }));

        let m = GramError::from_rpc(303, "PHONE_MIGRATE_4".to_string(), "auth.sendCode");
        assert!(matches!(
            m,
            GramError::Migrate {
                dc_id: 4,
                kind: MigrateKind::Phone
            }
        ));

        let p = GramError::from_rpc(400, "PEER_ID_INVALID".to_string(), "messages.sendMessage");
        assert!(matches!(p, GramError::PeerIdInvalid(_)));

        let f = GramError::from_rpc(400, "FILE_REFERENCE_EXPIRED".to_string(), "upload.getFile");
        assert!(matches!(f, GramError::FileReferenceExpired));
    }

    #[test]
    fn test_session_v3_and_string_roundtrip() {
        let mut s = SessionData::new(2, "149.154.167.50:443".to_string(), gramrs_crypto::AuthKey::from_bytes([0xAB; 256]), 99, -5);
        s.user_id = 123456;
        s.is_bot = true;
        s.pts = 42;
        s.qts = 7;
        s.channel_pts.insert(999_001, 55);
        s.upsert_peer(PeerEntry {
            id: 123456,
            access_hash: 777,
            kind: PeerKind::User,
            username: Some("testbot".to_string()),
        });

        let raw = s.to_bytes_v3(true).expect("v3 encode failed");
        let decoded = SessionData::from_bytes(&raw).expect("v3 decode failed");
        assert_eq!(decoded.pts, 42);
        assert_eq!(decoded.qts, 7);
        assert_eq!(decoded.channel_pts.get(&999_001), Some(&55));
        assert_eq!(decoded.peers.len(), 1);

        let sstr = s.to_session_string().expect("session_string encode");
        let from_str = SessionData::from_session_string(&sstr).expect("session_string decode");
        assert_eq!(from_str.dc_id, 2);
        assert_eq!(from_str.user_id, 123456);
    }

    #[test]
    fn test_file_id_roundtrip() {
        let m = MediaInfo {
            kind: "video".to_string(),
            id: 555_666_777,
            access_hash: -999_888_777,
            file_reference: vec![0, 0, 0, 1, 2, 0, 0, 3],
            dc_id: 4,
            file_name: Some("clip.mp4".to_string()),
            mime_type: Some("video/mp4".to_string()),
            size: 1024,
            thumb_size: String::new(),
            width: Some(1280),
            height: Some(720),
            duration: Some(12.5),
            title: None,
            performer: None,
            origin_chat_id: Some(42),
            origin_message_id: Some(10),
        };
        let fid = encode_file_id(&m);
        let decoded = decode_file_id(&fid).expect("file_id decode");
        assert_eq!(decoded.kind, "video");
        assert_eq!(decoded.id, m.id);
        assert_eq!(decoded.access_hash, m.access_hash);
        assert_eq!(decoded.file_reference, m.file_reference);
        assert_eq!(decoded.dc_id, 4);
    }

    #[test]
    fn test_filter_ast_and_command() {
        let mut cmds = HashSet::new();
        cmds.insert("start".to_string());
        let f = FilterExpr::and(
            FilterExpr::Private,
            FilterExpr::Command {
                commands: cmds,
                prefixes: vec!["/".to_string()],
                case_sensitive: false,
            },
        );
        let mut msg = IncomingMessage {
            id: 1,
            chat_id: 100,
            sender_id: 100,
            text: "/start@mybot hello world".to_string(),
            chat_type: "private".to_string(),
            ..Default::default()
        };
        let out = f.eval_message(&mut msg, 999, Some("mybot"));
        assert_eq!(out, FilterOutcome::Matched);
        assert_eq!(msg.command.as_deref(), Some("start"));
        assert_eq!(msg.args, "hello world");
    }

    #[test]
    fn test_formatting_unparse_roundtrip() {
        let (plain, ents) = parse_html("Hello <b>world</b> and <code>rust</code>!");
        assert_eq!(plain, "Hello world and rust!");
        let html = unparse_html(&plain, &ents);
        assert_eq!(html, "Hello <b>world</b> and <code>rust</code>!");
    }

    #[test]
    fn test_pbkdf2_hmac_sha512_vector() {
        // RFC 6070 / standard sanity check: deterministic 64-byte output
        let dk = auth::pbkdf2_hmac_sha512(b"password", b"salt", 2);
        assert_eq!(dk.len(), 64);
        assert_ne!(dk, [0u8; 64]);
    }

    #[test]
    fn test_pyrogram_and_telethon_session_migration() {
        // Pyrogram v2: >BI?256sQ? = 271 bytes
        let mut pyro = Vec::with_capacity(271);
        pyro.push(2u8); // dc_id
        pyro.extend_from_slice(&12345u32.to_be_bytes()); // api_id
        pyro.push(0u8); // test_mode = false
        pyro.extend_from_slice(&[0x42u8; 256]); // auth_key
        pyro.extend_from_slice(&987654321u64.to_be_bytes()); // user_id
        pyro.push(1u8); // is_bot = true
        let pyro_str = b64url_encode(&pyro);
        let decoded = SessionData::from_session_string(&pyro_str).expect("pyrogram decode");
        assert_eq!(decoded.dc_id, 2);
        assert_eq!(decoded.user_id, 987654321);
        assert!(decoded.is_bot);
        assert_eq!(decoded.auth_key.as_bytes(), &[0x42u8; 256]);

        // Telethon v1 IPv4: "1" + b64(dc_id(1) + ip(4) + port(2) + auth_key(256))
        let mut tele = Vec::with_capacity(263);
        tele.push(4u8);
        tele.extend_from_slice(&[149, 154, 167, 91]);
        tele.extend_from_slice(&443u16.to_be_bytes());
        tele.extend_from_slice(&[0x77u8; 256]);
        let tele_str = format!("1{}", b64url_encode(&tele));
        let decoded_t = SessionData::from_session_string(&tele_str).expect("telethon decode");
        assert_eq!(decoded_t.dc_id, 4);
        assert_eq!(decoded_t.addr, "149.154.167.91:443");
        assert_eq!(decoded_t.auth_key.as_bytes(), &[0x77u8; 256]);
    }

    #[test]
    fn test_proxy_config_parsing() {
        let p = ProxyConfig::from_parts("socks5", "127.0.0.1".to_string(), 1080, None, None)
            .expect("socks5 proxy");
        assert_eq!(p.kind, ProxyKind::Socks5);
        let h = ProxyConfig::from_parts(
            "http",
            "proxy.example.com".to_string(),
            8080,
            Some("user".to_string()),
            Some("pass".to_string()),
        )
        .expect("http proxy");
        assert_eq!(h.kind, ProxyKind::Http);
    }
}
