use gramrs_mtproto::{
    AdminLogEventInfo, AuthorizationInfo, AvailableEffectInfo, BirthdayInfo, BoostInfo,
    BoostsStatusInfo, BotInfoResult, BusinessChatLinkInfo, BusinessConnectionInfo,
    ChatlistInviteInfo, DialogFilterInfo, EmojiStatusInfo, FoundContactsInfo, GiftCodeInfo,
    InlineBotResultItem, InlineBotResultsInfo, MessageViewsInfo, MyBoostInfo, PhotoInfo,
    QuickReplyInfo, ReadParticipantInfo, SavedStarGiftInfo, StarGiftInfo, StarsBalanceInfo,
    StarsTransactionInfo, StickerSetInfo, StoryAlbumInfo, StoryInfo, TranscribedAudioInfo,
};
use std::sync::Arc;
use gramrs_mtproto::{
    b64url_encode, ChatInviteImporterInfo, GlobalPrivacySettingsInfo, IncomingChatBoost,
    IncomingChosenInlineResult, IncomingDeletedBusinessMessages, IncomingPreCheckoutQuery,
    IncomingShippingQuery, PaymentFormInfo, PrivacyRuleInfo, ShippingOptionInput,
    StarGiftCollectionInfo, StoryViewInfo, TelegramClient, UploadedFileInfo as CoreUploadedFileInfo,
};
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use crate::errors::to_py_err;

use crate::types::{Chat, Media, User};

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct Authorization {
    pub hash: i64,
    pub current: bool,
    pub official_app: bool,
    pub password_pending: bool,
    pub unconfirmed: bool,
    pub device_model: String,
    pub platform: String,
    pub system_version: String,
    pub api_id: i32,
    pub app_name: String,
    pub app_version: String,
    pub date_created: i32,
    pub date_active: i32,
    pub ip: String,
    pub country: String,
    pub region: String,
}

impl Authorization {
    pub fn from_core(a: AuthorizationInfo) -> Self {
        Self {
            hash: a.hash,
            current: a.current,
            official_app: a.official_app,
            password_pending: a.password_pending,
            unconfirmed: a.unconfirmed,
            device_model: a.device_model,
            platform: a.platform,
            system_version: a.system_version,
            api_id: a.api_id,
            app_name: a.app_name,
            app_version: a.app_version,
            date_created: a.date_created,
            date_active: a.date_active,
            ip: a.ip,
            country: a.country,
            region: a.region,
        }
    }
}

#[pymethods]
impl Authorization {
    fn __repr__(&self) -> String {
        format!(
            "Authorization(hash={}, app={:?}, device={:?}, current={})",
            self.hash, self.app_name, self.device_model, self.current
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct EmojiStatus {
    pub custom_emoji_id: Option<i64>,
    pub until_date: Option<i32>,
    pub collectible_id: Option<i64>,
    pub title: Option<String>,
    pub slug: Option<String>,
}

impl EmojiStatus {
    pub fn from_core(e: EmojiStatusInfo) -> Self {
        Self {
            custom_emoji_id: e.custom_emoji_id,
            until_date: e.until_date,
            collectible_id: e.collectible_id,
            title: e.title,
            slug: e.slug,
        }
    }
}

#[pymethods]
impl EmojiStatus {
    #[new]
    #[pyo3(signature = (custom_emoji_id=None, until_date=None))]
    pub fn new(custom_emoji_id: Option<i64>, until_date: Option<i32>) -> Self {
        Self {
            custom_emoji_id,
            until_date,
            collectible_id: None,
            title: None,
            slug: None,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "EmojiStatus(custom_emoji_id={:?}, until_date={:?})",
            self.custom_emoji_id, self.until_date
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct Birthday {
    pub day: i32,
    pub month: i32,
    pub year: Option<i32>,
}

impl Birthday {
    pub fn from_core(b: BirthdayInfo) -> Self {
        Self {
            day: b.day,
            month: b.month,
            year: b.year,
        }
    }
}

#[pymethods]
impl Birthday {
    #[new]
    #[pyo3(signature = (day, month, year=None))]
    pub fn new(day: i32, month: i32, year: Option<i32>) -> Self {
        Self { day, month, year }
    }

    fn __repr__(&self) -> String {
        format!(
            "Birthday(day={}, month={}, year={:?})",
            self.day, self.month, self.year
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct Photo {
    pub id: i64,
    pub access_hash: i64,
    pub file_reference: Vec<u8>,
    pub date: i32,
    pub dc_id: i32,
    pub has_video: bool,
    pub file_id: String,
    pub file_unique_id: String,
}

impl Photo {
    pub fn from_core(p: PhotoInfo) -> Self {
        Self {
            id: p.id,
            access_hash: p.access_hash,
            file_reference: p.file_reference,
            date: p.date,
            dc_id: p.dc_id,
            has_video: p.has_video,
            file_id: p.file_id,
            file_unique_id: p.file_unique_id,
        }
    }
}

#[pymethods]
impl Photo {
    fn __repr__(&self) -> String {
        format!("Photo(id={}, file_id={:?})", self.id, self.file_id)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct Story {
    pub id: i32,
    pub chat_id: i64,
    pub from_id: Option<i64>,
    pub date: i32,
    pub expire_date: i32,
    pub caption: Option<String>,
    pub pinned: bool,
    pub public: bool,
    pub close_friends: bool,
    pub contacts: bool,
    pub selected_contacts: bool,
    pub noforwards: bool,
    pub edited: bool,
    pub outgoing: bool,
    pub views_count: Option<i32>,
    pub forwards_count: Option<i32>,
    pub reactions_count: Option<i32>,
    pub media: Option<Media>,
    pub albums: Vec<i32>,
}

impl Story {
    pub fn from_core(s: StoryInfo) -> Self {
        Self {
            id: s.id,
            chat_id: s.chat_id,
            from_id: s.from_id,
            date: s.date,
            expire_date: s.expire_date,
            caption: s.caption,
            pinned: s.pinned,
            public: s.public,
            close_friends: s.close_friends,
            contacts: s.contacts,
            selected_contacts: s.selected_contacts,
            noforwards: s.noforwards,
            edited: s.edited,
            outgoing: s.outgoing,
            views_count: s.views_count,
            forwards_count: s.forwards_count,
            reactions_count: s.reactions_count,
            media: s.media.map(Media::from_core),
            albums: s.albums,
        }
    }
}

#[pymethods]
impl Story {
    fn __repr__(&self) -> String {
        format!(
            "Story(id={}, chat_id={}, views={:?})",
            self.id, self.chat_id, self.views_count
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct StoryAlbum {
    pub album_id: i32,
    pub title: String,
}

impl StoryAlbum {
    pub fn from_core(a: StoryAlbumInfo) -> Self {
        Self {
            album_id: a.album_id,
            title: a.title,
        }
    }
}

#[pymethods]
impl StoryAlbum {
    fn __repr__(&self) -> String {
        format!("StoryAlbum(album_id={}, title={:?})", self.album_id, self.title)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct StarsBalance {
    pub amount: i64,
    pub nanos: i32,
    pub is_ton: bool,
}

impl StarsBalance {
    pub fn from_core(b: StarsBalanceInfo) -> Self {
        Self {
            amount: b.amount,
            nanos: b.nanos,
            is_ton: b.is_ton,
        }
    }
}

#[pymethods]
impl StarsBalance {
    fn __repr__(&self) -> String {
        format!(
            "StarsBalance(amount={}, nanos={}, is_ton={})",
            self.amount, self.nanos, self.is_ton
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct StarsTransaction {
    pub id: String,
    pub amount: i64,
    pub nanos: i32,
    pub is_ton: bool,
    pub date: i32,
    pub peer_type: String,
    pub peer_id: Option<i64>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub msg_id: Option<i32>,
    pub refund: bool,
    pub pending: bool,
    pub failed: bool,
    pub is_gift: bool,
    pub is_reaction: bool,
    pub is_stargift_upgrade: bool,
}

impl StarsTransaction {
    pub fn from_core(t: StarsTransactionInfo) -> Self {
        Self {
            id: t.id,
            amount: t.amount,
            nanos: t.nanos,
            is_ton: t.is_ton,
            date: t.date,
            peer_type: t.peer_type,
            peer_id: t.peer_id,
            title: t.title,
            description: t.description,
            msg_id: t.msg_id,
            refund: t.refund,
            pending: t.pending,
            failed: t.failed,
            is_gift: t.is_gift,
            is_reaction: t.is_reaction,
            is_stargift_upgrade: t.is_stargift_upgrade,
        }
    }
}

#[pymethods]
impl StarsTransaction {
    fn __repr__(&self) -> String {
        format!(
            "StarsTransaction(id={:?}, amount={}, peer_type={:?})",
            self.id, self.amount, self.peer_type
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct StarGift {
    pub id: i64,
    pub title: Option<String>,
    pub stars: i64,
    pub convert_stars: i64,
    pub upgrade_stars: Option<i64>,
    pub limited: bool,
    pub sold_out: bool,
    pub birthday: bool,
    pub require_premium: bool,
    pub availability_remains: Option<i32>,
    pub availability_total: Option<i32>,
    pub is_unique: bool,
    pub slug: Option<String>,
    pub num: Option<i32>,
    pub sticker_document_id: Option<i64>,
}

impl StarGift {
    pub fn from_core(g: StarGiftInfo) -> Self {
        Self {
            id: g.id,
            title: g.title,
            stars: g.stars,
            convert_stars: g.convert_stars,
            upgrade_stars: g.upgrade_stars,
            limited: g.limited,
            sold_out: g.sold_out,
            birthday: g.birthday,
            require_premium: g.require_premium,
            availability_remains: g.availability_remains,
            availability_total: g.availability_total,
            is_unique: g.is_unique,
            slug: g.slug,
            num: g.num,
            sticker_document_id: g.sticker_document_id,
        }
    }
}

#[pymethods]
impl StarGift {
    fn __repr__(&self) -> String {
        format!(
            "StarGift(id={}, stars={}, unique={})",
            self.id, self.stars, self.is_unique
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct SavedStarGift {
    pub gift: StarGift,
    pub from_id: Option<i64>,
    pub date: i32,
    pub msg_id: Option<i32>,
    pub saved_id: Option<i64>,
    pub message: Option<String>,
    pub name_hidden: bool,
    pub unsaved: bool,
    pub refunded: bool,
    pub can_upgrade: bool,
    pub pinned_to_top: bool,
    pub convert_stars: Option<i64>,
    pub upgrade_stars: Option<i64>,
    pub transfer_stars: Option<i64>,
}

impl SavedStarGift {
    pub fn from_core(s: SavedStarGiftInfo) -> Self {
        Self {
            gift: StarGift::from_core(s.gift),
            from_id: s.from_id,
            date: s.date,
            msg_id: s.msg_id,
            saved_id: s.saved_id,
            message: s.message,
            name_hidden: s.name_hidden,
            unsaved: s.unsaved,
            refunded: s.refunded,
            can_upgrade: s.can_upgrade,
            pinned_to_top: s.pinned_to_top,
            convert_stars: s.convert_stars,
            upgrade_stars: s.upgrade_stars,
            transfer_stars: s.transfer_stars,
        }
    }
}

#[pymethods]
impl SavedStarGift {
    fn __repr__(&self) -> String {
        format!(
            "SavedStarGift(gift_id={}, msg_id={:?}, saved_id={:?})",
            self.gift.id, self.msg_id, self.saved_id
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct GiftCode {
    pub slug: String,
    pub via_giveaway: bool,
    pub from_id: Option<i64>,
    pub to_id: Option<i64>,
    pub giveaway_msg_id: Option<i32>,
    pub date: i32,
    pub days: i32,
    pub used_date: Option<i32>,
}

impl GiftCode {
    pub fn from_core(c: GiftCodeInfo) -> Self {
        Self {
            slug: c.slug,
            via_giveaway: c.via_giveaway,
            from_id: c.from_id,
            to_id: c.to_id,
            giveaway_msg_id: c.giveaway_msg_id,
            date: c.date,
            days: c.days,
            used_date: c.used_date,
        }
    }
}

#[pymethods]
impl GiftCode {
    fn __repr__(&self) -> String {
        format!("GiftCode(slug={:?}, days={})", self.slug, self.days)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct Boost {
    pub id: String,
    pub user_id: Option<i64>,
    pub date: i32,
    pub expires: i32,
    pub gift: bool,
    pub giveaway: bool,
    pub unclaimed: bool,
    pub giveaway_msg_id: Option<i32>,
    pub used_gift_slug: Option<String>,
    pub multiplier: Option<i32>,
    pub stars: Option<i64>,
}

impl Boost {
    pub fn from_core(b: BoostInfo) -> Self {
        Self {
            id: b.id,
            user_id: b.user_id,
            date: b.date,
            expires: b.expires,
            gift: b.gift,
            giveaway: b.giveaway,
            unclaimed: b.unclaimed,
            giveaway_msg_id: b.giveaway_msg_id,
            used_gift_slug: b.used_gift_slug,
            multiplier: b.multiplier,
            stars: b.stars,
        }
    }
}

#[pymethods]
impl Boost {
    fn __repr__(&self) -> String {
        format!("Boost(id={:?}, user_id={:?})", self.id, self.user_id)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct MyBoost {
    pub slot: i32,
    pub peer_id: Option<i64>,
    pub date: i32,
    pub expires: i32,
    pub cooldown_until_date: Option<i32>,
}

impl MyBoost {
    pub fn from_core(b: MyBoostInfo) -> Self {
        Self {
            slot: b.slot,
            peer_id: b.peer_id,
            date: b.date,
            expires: b.expires,
            cooldown_until_date: b.cooldown_until_date,
        }
    }
}

#[pymethods]
impl MyBoost {
    fn __repr__(&self) -> String {
        format!("MyBoost(slot={}, peer_id={:?})", self.slot, self.peer_id)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct BoostsStatus {
    pub my_boost: bool,
    pub level: i32,
    pub current_level_boosts: i32,
    pub boosts: i32,
    pub gift_boosts: Option<i32>,
    pub next_level_boosts: Option<i32>,
    pub boost_url: String,
    pub my_boost_slots: Vec<i32>,
}

impl BoostsStatus {
    pub fn from_core(s: BoostsStatusInfo) -> Self {
        Self {
            my_boost: s.my_boost,
            level: s.level,
            current_level_boosts: s.current_level_boosts,
            boosts: s.boosts,
            gift_boosts: s.gift_boosts,
            next_level_boosts: s.next_level_boosts,
            boost_url: s.boost_url,
            my_boost_slots: s.my_boost_slots,
        }
    }
}

#[pymethods]
impl BoostsStatus {
    fn __repr__(&self) -> String {
        format!(
            "BoostsStatus(level={}, boosts={}, url={:?})",
            self.level, self.boosts, self.boost_url
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct Folder {
    pub id: i32,
    pub title: String,
    pub emoticon: Option<String>,
    pub color: Option<i32>,
    pub is_chatlist: bool,
    pub contacts: bool,
    pub non_contacts: bool,
    pub groups: bool,
    pub broadcasts: bool,
    pub bots: bool,
    pub exclude_muted: bool,
    pub exclude_read: bool,
    pub exclude_archived: bool,
    pub pinned_peer_ids: Vec<i64>,
    pub include_peer_ids: Vec<i64>,
    pub exclude_peer_ids: Vec<i64>,
}

impl Folder {
    pub fn from_core(f: DialogFilterInfo) -> Self {
        Self {
            id: f.id,
            title: f.title,
            emoticon: f.emoticon,
            color: f.color,
            is_chatlist: f.is_chatlist,
            contacts: f.contacts,
            non_contacts: f.non_contacts,
            groups: f.groups,
            broadcasts: f.broadcasts,
            bots: f.bots,
            exclude_muted: f.exclude_muted,
            exclude_read: f.exclude_read,
            exclude_archived: f.exclude_archived,
            pinned_peer_ids: f.pinned_peer_ids,
            include_peer_ids: f.include_peer_ids,
            exclude_peer_ids: f.exclude_peer_ids,
        }
    }
}

#[pymethods]
impl Folder {
    fn __repr__(&self) -> String {
        format!("Folder(id={}, title={:?})", self.id, self.title)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct FolderInvite {
    pub title: String,
    pub emoticon: Option<String>,
    pub already_joined: bool,
    pub filter_id: Option<i32>,
    pub peer_ids: Vec<i64>,
    pub missing_peer_ids: Vec<i64>,
}

impl FolderInvite {
    pub fn from_core(i: ChatlistInviteInfo) -> Self {
        Self {
            title: i.title,
            emoticon: i.emoticon,
            already_joined: i.already_joined,
            filter_id: i.filter_id,
            peer_ids: i.peer_ids,
            missing_peer_ids: i.missing_peer_ids,
        }
    }
}

#[pymethods]
impl FolderInvite {
    fn __repr__(&self) -> String {
        format!(
            "FolderInvite(title={:?}, already_joined={})",
            self.title, self.already_joined
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct BusinessConnection {
    pub connection_id: String,
    pub user_id: i64,
    pub dc_id: i32,
    pub date: i32,
    pub disabled: bool,
}

impl BusinessConnection {
    pub fn from_core(b: BusinessConnectionInfo) -> Self {
        Self {
            connection_id: b.connection_id,
            user_id: b.user_id,
            dc_id: b.dc_id,
            date: b.date,
            disabled: b.disabled,
        }
    }
}

#[pymethods]
impl BusinessConnection {
    fn __repr__(&self) -> String {
        format!(
            "BusinessConnection(id={:?}, user_id={}, disabled={})",
            self.connection_id, self.user_id, self.disabled
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct BusinessChatLink {
    pub link: String,
    pub message: String,
    pub title: Option<String>,
    pub views: i32,
}

impl BusinessChatLink {
    pub fn from_core(l: BusinessChatLinkInfo) -> Self {
        Self {
            link: l.link,
            message: l.message,
            title: l.title,
            views: l.views,
        }
    }
}

#[pymethods]
impl BusinessChatLink {
    fn __repr__(&self) -> String {
        format!("BusinessChatLink(link={:?}, views={})", self.link, self.views)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct QuickReply {
    pub shortcut_id: i32,
    pub shortcut: String,
    pub top_message: i32,
    pub count: i32,
}

impl QuickReply {
    pub fn from_core(q: QuickReplyInfo) -> Self {
        Self {
            shortcut_id: q.shortcut_id,
            shortcut: q.shortcut,
            top_message: q.top_message,
            count: q.count,
        }
    }
}

#[pymethods]
impl QuickReply {
    fn __repr__(&self) -> String {
        format!(
            "QuickReply(id={}, shortcut={:?}, count={})",
            self.shortcut_id, self.shortcut, self.count
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct StickerSet {
    pub id: i64,
    pub access_hash: i64,
    pub title: String,
    pub short_name: String,
    pub count: i32,
    pub official: bool,
    pub masks: bool,
    pub emojis: bool,
    pub archived: bool,
    pub stickers: Vec<Media>,
}

impl StickerSet {
    pub fn from_core(s: StickerSetInfo) -> Self {
        Self {
            id: s.id,
            access_hash: s.access_hash,
            title: s.title,
            short_name: s.short_name,
            count: s.count,
            official: s.official,
            masks: s.masks,
            emojis: s.emojis,
            archived: s.archived,
            stickers: s.stickers.into_iter().map(Media::from_core).collect(),
        }
    }
}

#[pymethods]
impl StickerSet {
    fn __repr__(&self) -> String {
        format!(
            "StickerSet(short_name={:?}, title={:?}, count={})",
            self.short_name, self.title, self.count
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct TranscribedAudio {
    pub transcription_id: i64,
    pub text: String,
    pub pending: bool,
    pub trial_remains_num: Option<i32>,
    pub trial_remains_until_date: Option<i32>,
}

impl TranscribedAudio {
    pub fn from_core(t: TranscribedAudioInfo) -> Self {
        Self {
            transcription_id: t.transcription_id,
            text: t.text,
            pending: t.pending,
            trial_remains_num: t.trial_remains_num,
            trial_remains_until_date: t.trial_remains_until_date,
        }
    }
}

#[pymethods]
impl TranscribedAudio {
    fn __repr__(&self) -> String {
        format!(
            "TranscribedAudio(pending={}, text={:?})",
            self.pending, self.text
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct AvailableEffect {
    pub id: i64,
    pub emoticon: String,
    pub premium_required: bool,
    pub effect_sticker_id: i64,
    pub effect_animation_id: Option<i64>,
}

impl AvailableEffect {
    pub fn from_core(e: AvailableEffectInfo) -> Self {
        Self {
            id: e.id,
            emoticon: e.emoticon,
            premium_required: e.premium_required,
            effect_sticker_id: e.effect_sticker_id,
            effect_animation_id: e.effect_animation_id,
        }
    }
}

#[pymethods]
impl AvailableEffect {
    fn __repr__(&self) -> String {
        format!(
            "AvailableEffect(id={}, emoticon={:?})",
            self.id, self.emoticon
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct ReadParticipant {
    pub user_id: i64,
    pub date: i32,
}

impl ReadParticipant {
    pub fn from_core(r: ReadParticipantInfo) -> Self {
        Self {
            user_id: r.user_id,
            date: r.date,
        }
    }
}

#[pymethods]
impl ReadParticipant {
    fn __repr__(&self) -> String {
        format!(
            "ReadParticipant(user_id={}, date={})",
            self.user_id, self.date
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct MessageViews {
    pub views: Option<i32>,
    pub forwards: Option<i32>,
    pub replies_count: Option<i32>,
}

impl MessageViews {
    pub fn from_core(m: MessageViewsInfo) -> Self {
        Self {
            views: m.views,
            forwards: m.forwards,
            replies_count: m.replies_count,
        }
    }
}

#[pymethods]
impl MessageViews {
    fn __repr__(&self) -> String {
        format!(
            "MessageViews(views={:?}, forwards={:?}, replies={:?})",
            self.views, self.forwards, self.replies_count
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct AdminLogEvent {
    pub id: i64,
    pub date: i32,
    pub user_id: i64,
    pub action: String,
}

impl AdminLogEvent {
    pub fn from_core(e: AdminLogEventInfo) -> Self {
        Self {
            id: e.id,
            date: e.date,
            user_id: e.user_id,
            action: e.action,
        }
    }
}

#[pymethods]
impl AdminLogEvent {
    fn __repr__(&self) -> String {
        format!(
            "AdminLogEvent(id={}, user_id={}, date={})",
            self.id, self.user_id, self.date
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct BotInfo {
    pub name: String,
    pub about: String,
    pub description: String,
}

impl BotInfo {
    pub fn from_core(b: BotInfoResult) -> Self {
        Self {
            name: b.name,
            about: b.about,
            description: b.description,
        }
    }
}

#[pymethods]
impl BotInfo {
    fn __repr__(&self) -> String {
        format!("BotInfo(name={:?})", self.name)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct InlineBotResult {
    pub id: String,
    pub result_type: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
}

impl InlineBotResult {
    pub fn from_core(r: InlineBotResultItem) -> Self {
        Self {
            id: r.id,
            result_type: r.result_type,
            title: r.title,
            description: r.description,
            url: r.url,
        }
    }
}

#[pymethods]
impl InlineBotResult {
    fn __repr__(&self) -> String {
        format!(
            "InlineBotResult(id={:?}, type={:?}, title={:?})",
            self.id, self.result_type, self.title
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct InlineBotResults {
    pub query_id: i64,
    pub gallery: bool,
    pub next_offset: Option<String>,
    pub cache_time: i32,
    pub results: Vec<InlineBotResult>,
}

impl InlineBotResults {
    pub fn from_core(r: InlineBotResultsInfo) -> Self {
        Self {
            query_id: r.query_id,
            gallery: r.gallery,
            next_offset: r.next_offset,
            cache_time: r.cache_time,
            results: r.results.into_iter().map(InlineBotResult::from_core).collect(),
        }
    }
}

#[pymethods]
impl InlineBotResults {
    fn __repr__(&self) -> String {
        format!(
            "InlineBotResults(query_id={}, results={})",
            self.query_id,
            self.results.len()
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone)]
pub struct FoundContacts {
    pub users: Vec<User>,
    pub chats: Vec<Chat>,
}

impl FoundContacts {
    pub fn from_core(f: FoundContactsInfo) -> Self {
        Self {
            users: f.users.into_iter().map(|u| User::from_core(u, None)).collect(),
            chats: f.chats.into_iter().map(|c| Chat::from_core(c, None)).collect(),
        }
    }
}

#[pymethods]
impl FoundContacts {
    fn __repr__(&self) -> String {
        format!(
            "FoundContacts(users={}, chats={})",
            self.users.len(),
            self.chats.len()
        )
    }
}


// =============================================================================
// GramRs v4 Zero-Gaps PyO3 Event & Domain Types
// =============================================================================

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct PreCheckoutQuery {
    #[pyo3(get)]
    pub id: i64,
    #[pyo3(get)]
    pub user_id: i64,
    #[pyo3(get)]
    pub currency: String,
    #[pyo3(get)]
    pub total_amount: i64,
    payload_bytes: Vec<u8>,
    #[pyo3(get)]
    pub shipping_option_id: Option<String>,
    client: Arc<TelegramClient>,
}

impl PreCheckoutQuery {
    pub fn from_core(q: IncomingPreCheckoutQuery, client: Arc<TelegramClient>) -> Self {
        Self {
            id: q.id,
            user_id: q.user_id,
            currency: q.currency,
            total_amount: q.total_amount,
            payload_bytes: q.payload,
            shipping_option_id: q.shipping_option_id,
            client,
        }
    }
}

#[pymethods]
impl PreCheckoutQuery {
    #[getter]
    pub fn payload<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.payload_bytes)
    }

    #[pyo3(signature = (ok=true, error_message=None))]
    pub fn answer<'py>(
        &self,
        py: Python<'py>,
        ok: bool,
        error_message: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.client);
        let qid = self.id;
        let err = if ok { None } else { error_message.or_else(|| Some("Payment declined".to_string())) };
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.answer_pre_checkout_query(qid, ok, err)
                .await
                .map_err(to_py_err)
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "PreCheckoutQuery(id={}, user_id={}, currency={:?}, total_amount={})",
            self.id, self.user_id, self.currency, self.total_amount
        )
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct ShippingQuery {
    #[pyo3(get)]
    pub id: i64,
    #[pyo3(get)]
    pub user_id: i64,
    payload_bytes: Vec<u8>,
    client: Arc<TelegramClient>,
}

impl ShippingQuery {
    pub fn from_core(q: IncomingShippingQuery, client: Arc<TelegramClient>) -> Self {
        Self {
            id: q.id,
            user_id: q.user_id,
            payload_bytes: q.payload,
            client,
        }
    }
}

#[pymethods]
impl ShippingQuery {
    #[getter]
    pub fn payload<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.payload_bytes)
    }

    #[pyo3(signature = (ok=true, shipping_options=None, error_message=None))]
    pub fn answer<'py>(
        &self,
        py: Python<'py>,
        ok: bool,
        shipping_options: Option<Vec<(String, String, Vec<(String, i64)>)>>,
        error_message: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.client);
        let qid = self.id;
        let opts: Vec<ShippingOptionInput> = shipping_options
            .unwrap_or_default()
            .into_iter()
            .map(|(id, title, prices)| ShippingOptionInput { id, title, prices })
            .collect();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.answer_shipping_query(qid, if ok { Some(opts) } else { None }, error_message)
                .await
                .map_err(to_py_err)
        })
    }

    fn __repr__(&self) -> String {
        format!("ShippingQuery(id={}, user_id={})", self.id, self.user_id)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct DeletedBusinessMessages {
    pub connection_id: String,
    pub chat_id: i64,
    pub message_ids: Vec<i32>,
}

impl DeletedBusinessMessages {
    pub fn from_core(d: IncomingDeletedBusinessMessages) -> Self {
        Self {
            connection_id: d.connection_id,
            chat_id: d.chat_id,
            message_ids: d.message_ids,
        }
    }
}

#[pymethods]
impl DeletedBusinessMessages {
    fn __repr__(&self) -> String {
        format!(
            "DeletedBusinessMessages(connection_id={:?}, chat_id={}, count={})",
            self.connection_id,
            self.chat_id,
            self.message_ids.len()
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct ChatBoost {
    pub chat_id: i64,
    pub boost: Boost,
}

impl ChatBoost {
    pub fn from_core(b: IncomingChatBoost) -> Self {
        Self {
            chat_id: b.chat_id,
            boost: Boost::from_core(b.boost),
        }
    }
}

#[pymethods]
impl ChatBoost {
    fn __repr__(&self) -> String {
        format!("ChatBoost(chat_id={}, boost={:?})", self.chat_id, self.boost.id)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct ChosenInlineResult {
    pub result_id: String,
    pub user_id: i64,
    pub query: String,
    pub inline_message_id: Option<String>,
}

impl ChosenInlineResult {
    pub fn from_core(c: IncomingChosenInlineResult) -> Self {
        Self {
            result_id: c.result_id,
            user_id: c.user_id,
            query: c.query,
            inline_message_id: c.inline_message_id.map(|b| b64url_encode(&b)),
        }
    }
}

#[pymethods]
impl ChosenInlineResult {
    fn __repr__(&self) -> String {
        format!(
            "ChosenInlineResult(result_id={:?}, user_id={}, query={:?})",
            self.result_id, self.user_id, self.query
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct PrivacyRule {
    pub kind: String,
    pub users: Vec<i64>,
    pub chats: Vec<i64>,
}

impl PrivacyRule {
    pub fn from_core(r: PrivacyRuleInfo) -> Self {
        Self {
            kind: r.kind,
            users: r.users,
            chats: r.chats,
        }
    }
}

#[pymethods]
impl PrivacyRule {
    fn __repr__(&self) -> String {
        format!(
            "PrivacyRule(kind={:?}, users={}, chats={})",
            self.kind,
            self.users.len(),
            self.chats.len()
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct GlobalPrivacySettings {
    pub archive_and_mute_new_noncontact_peers: bool,
    pub keep_archived_unmuted: bool,
    pub keep_archived_folders: bool,
    pub hide_read_marks: bool,
    pub new_noncontact_peers_require_premium: bool,
    pub display_gifts_button: bool,
    pub noncontact_peers_paid_stars: Option<i64>,
}

impl GlobalPrivacySettings {
    pub fn from_core(s: GlobalPrivacySettingsInfo) -> Self {
        Self {
            archive_and_mute_new_noncontact_peers: s.archive_and_mute_new_noncontact_peers,
            keep_archived_unmuted: s.keep_archived_unmuted,
            keep_archived_folders: s.keep_archived_folders,
            hide_read_marks: s.hide_read_marks,
            new_noncontact_peers_require_premium: s.new_noncontact_peers_require_premium,
            display_gifts_button: s.display_gifts_button,
            noncontact_peers_paid_stars: s.noncontact_peers_paid_stars,
        }
    }
}

#[pymethods]
impl GlobalPrivacySettings {
    fn __repr__(&self) -> String {
        format!(
            "GlobalPrivacySettings(hide_read_marks={}, paid_stars={:?})",
            self.hide_read_marks, self.noncontact_peers_paid_stars
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct ChatInviteImporter {
    pub user_id: i64,
    pub date: i32,
    pub requested: bool,
    pub via_chatlist: bool,
    pub about: Option<String>,
    pub approved_by: Option<i64>,
}

impl ChatInviteImporter {
    pub fn from_core(i: ChatInviteImporterInfo) -> Self {
        Self {
            user_id: i.user_id,
            date: i.date,
            requested: i.requested,
            via_chatlist: i.via_chatlist,
            about: i.about,
            approved_by: i.approved_by,
        }
    }
}

#[pymethods]
impl ChatInviteImporter {
    fn __repr__(&self) -> String {
        format!(
            "ChatInviteImporter(user_id={}, requested={})",
            self.user_id, self.requested
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct StoryView {
    pub user_id: i64,
    pub date: i32,
    pub blocked: bool,
    pub blocked_my_stories_from: bool,
    pub reaction: Option<String>,
}

impl StoryView {
    pub fn from_core(v: StoryViewInfo) -> Self {
        Self {
            user_id: v.user_id,
            date: v.date,
            blocked: v.blocked,
            blocked_my_stories_from: v.blocked_my_stories_from,
            reaction: v.reaction,
        }
    }
}

#[pymethods]
impl StoryView {
    fn __repr__(&self) -> String {
        format!(
            "StoryView(user_id={}, date={}, reaction={:?})",
            self.user_id, self.date, self.reaction
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct StarGiftCollection {
    pub collection_id: i32,
    pub title: String,
    pub gifts_count: i32,
}

impl StarGiftCollection {
    pub fn from_core(c: StarGiftCollectionInfo) -> Self {
        Self {
            collection_id: c.collection_id,
            title: c.title,
            gifts_count: c.gifts_count,
        }
    }
}

#[pymethods]
impl StarGiftCollection {
    fn __repr__(&self) -> String {
        format!(
            "StarGiftCollection(id={}, title={:?}, gifts_count={})",
            self.collection_id, self.title, self.gifts_count
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct PaymentForm {
    pub form_id: i64,
    pub bot_id: i64,
    pub title: String,
    pub description: String,
    pub currency: String,
    pub is_stars: bool,
    pub url: Option<String>,
}

impl PaymentForm {
    pub fn from_core(p: PaymentFormInfo) -> Self {
        Self {
            form_id: p.form_id,
            bot_id: p.bot_id,
            title: p.title,
            description: p.description,
            currency: p.currency,
            is_stars: p.is_stars,
            url: p.url,
        }
    }
}

#[pymethods]
impl PaymentForm {
    fn __repr__(&self) -> String {
        format!(
            "PaymentForm(form_id={}, title={:?}, currency={:?}, is_stars={})",
            self.form_id, self.title, self.currency, self.is_stars
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct UploadedFileInfo {
    pub id: i64,
    pub parts: i32,
    pub name: String,
    pub is_big: bool,
}

impl UploadedFileInfo {
    pub fn from_core(u: CoreUploadedFileInfo) -> Self {
        Self {
            id: u.id,
            parts: u.parts,
            name: u.name,
            is_big: u.is_big,
        }
    }
}

#[pymethods]
impl UploadedFileInfo {
    fn __repr__(&self) -> String {
        format!(
            "UploadedFileInfo(id={}, parts={}, name={:?}, is_big={})",
            self.id, self.parts, self.name, self.is_big
        )
    }
}
