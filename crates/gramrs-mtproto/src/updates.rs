use crate::media::extract_media_info;
use crate::session::{PeerEntry, PeerKind};
use crate::types::{
    BoostInfo, BusinessConnectionInfo, IncomingCallbackQuery, IncomingChatBoost,
    IncomingChatJoinRequest, IncomingChatMemberUpdated, IncomingChosenInlineResult,
    IncomingDeletedBusinessMessages, IncomingEvent, IncomingInlineQuery, IncomingMessage,
    IncomingMessageReaction, IncomingPreCheckoutQuery, IncomingShippingQuery, PollInfo, StoryInfo,
};
use gramrs_tl::{enums, types};
use std::collections::{HashMap, HashSet, VecDeque};

const DEDUP_RING_CAPACITY: usize = 4096;

/// Persistent MTProto update state (`pts`, `qts`, `date`, `seq`, `channel_pts`)
/// plus a 4,096-entry deduplication ring buffer to prevent duplicate event delivery during gap recovery.
#[derive(Clone, Debug, Default)]
pub struct UpdateState {
    pub pts: i32,
    pub qts: i32,
    pub date: i32,
    pub seq: i32,
    pub channel_pts: HashMap<i64, i32>,
    seen_order: VecDeque<(i64, i32)>,
    seen_set: HashSet<(i64, i32)>,
}

impl UpdateState {
    pub fn new(
        pts: i32,
        qts: i32,
        date: i32,
        seq: i32,
        channel_pts: HashMap<i64, i32>,
    ) -> Self {
        Self {
            pts,
            qts,
            date,
            seq,
            channel_pts,
            seen_order: VecDeque::with_capacity(DEDUP_RING_CAPACITY),
            seen_set: HashSet::with_capacity(DEDUP_RING_CAPACITY),
        }
    }

    /// Returns `true` if `(chat_id, msg_id)` is new; returns `false` if already seen recently.
    pub fn mark_seen(&mut self, chat_id: i64, msg_id: i32) -> bool {
        let key = (chat_id, msg_id);
        if !self.seen_set.insert(key) {
            return false;
        }
        self.seen_order.push_back(key);
        if self.seen_order.len() > DEDUP_RING_CAPACITY {
            if let Some(old) = self.seen_order.pop_front() {
                self.seen_set.remove(&old);
            }
        }
        true
    }

    pub fn advance_pts(&mut self, pts: i32) {
        if pts > self.pts {
            self.pts = pts;
        }
    }

    pub fn advance_qts(&mut self, qts: i32) {
        if qts > self.qts {
            self.qts = qts;
        }
    }

    pub fn advance_channel_pts(&mut self, channel_id: i64, pts: i32) {
        let entry = self.channel_pts.entry(channel_id).or_insert(0);
        if pts > *entry {
            *entry = pts;
        }
    }
}

/// Signals returned alongside extracted events when gap recovery is needed.
#[derive(Clone, Debug, Default)]
pub struct UpdateExtractionResult {
    pub events: Vec<IncomingEvent>,
    pub need_difference: bool,
    pub channels_too_long: Vec<i64>,
}

/// Converts a TL `Peer` into a Bot-API marked `chat_id` and `chat_type`.
pub fn peer_to_marked_id(peer: &enums::Peer, peers: &HashMap<i64, PeerEntry>) -> (i64, String) {
    match peer {
        enums::Peer::PeerUser(u) => (u.user_id, "private".to_string()),
        enums::Peer::PeerChat(c) => (-c.chat_id, "group".to_string()),
        enums::Peer::PeerChannel(ch) => {
            let marked = -1_000_000_000_000 - ch.channel_id;
            let kind = peers
                .get(&marked)
                .map(|e| match e.kind {
                    PeerKind::Channel => "supergroup".to_string(),
                    PeerKind::Chat => "group".to_string(),
                    PeerKind::User => "private".to_string(),
                })
                .unwrap_or_else(|| "supergroup".to_string());
            (marked, kind)
        }
    }
}

fn peer_raw_user_id(peer: &enums::Peer) -> i64 {
    match peer {
        enums::Peer::PeerUser(u) => u.user_id,
        enums::Peer::PeerChat(c) => -c.chat_id,
        enums::Peer::PeerChannel(ch) => -1_000_000_000_000 - ch.channel_id,
    }
}

fn reaction_to_string(r: &enums::Reaction) -> String {
    match r {
        enums::Reaction::ReactionEmoji(e) => e.emoticon.clone(),
        enums::Reaction::ReactionCustomEmoji(c) => format!("custom:{}", c.document_id),
        enums::Reaction::ReactionPaid => "paid".to_string(),
        enums::Reaction::ReactionEmpty => String::new(),
    }
}

fn chat_participant_status(p: &enums::ChatParticipant) -> String {
    match p {
        enums::ChatParticipant::ChatParticipantCreator(_) => "owner".to_string(),
        enums::ChatParticipant::ChatParticipantAdmin(_) => "administrator".to_string(),
        enums::ChatParticipant::ChatParticipant(_) => "member".to_string(),
    }
}

fn channel_participant_status(p: &enums::ChannelParticipant) -> String {
    match p {
        enums::ChannelParticipant::ChannelParticipantCreator(_) => "owner".to_string(),
        enums::ChannelParticipant::ChannelParticipantAdmin(_) => "administrator".to_string(),
        enums::ChannelParticipant::ChannelParticipant(_)
        | enums::ChannelParticipant::ChannelParticipantSelf(_) => "member".to_string(),
        enums::ChannelParticipant::ChannelParticipantBanned(b) => {
            let enums::ChatBannedRights::ChatBannedRights(r) = &b.banned_rights;
            if r.view_messages || b.left {
                "banned".to_string()
            } else {
                "restricted".to_string()
            }
        }
        enums::ChannelParticipant::ChannelParticipantLeft(_) => "left".to_string(),
    }
}

/// Converts a TL `types::Message` into an `IncomingMessage` with full metadata and media origin.
pub fn message_from_tl(msg: &types::Message, peers: &HashMap<i64, PeerEntry>) -> IncomingMessage {
    let (chat_id, chat_type) = peer_to_marked_id(&msg.peer_id, peers);
    let sender_id = msg
        .from_id
        .as_ref()
        .map(peer_raw_user_id)
        .unwrap_or(chat_id);

    let mut media = msg.media.as_ref().and_then(extract_media_info);
    if let Some(ref mut m) = media {
        m.origin_chat_id = Some(chat_id);
        m.origin_message_id = Some(msg.id);
    }

    let (has_spoiler, poll) = match &msg.media {
        Some(enums::MessageMedia::MessageMediaPhoto(p)) => (p.spoiler, None),
        Some(enums::MessageMedia::MessageMediaDocument(d)) => (d.spoiler, None),
        Some(enums::MessageMedia::MessageMediaPoll(mp)) => {
            let enums::Poll::Poll(p) = &mp.poll;
            let enums::PollResults::PollResults(r) = &mp.results;
            (false, Some(PollInfo::from_tl(p, Some(r))))
        }
        _ => (false, None),
    };

    let (reply_to_message_id, message_thread_id) = match &msg.reply_to {
        Some(enums::MessageReplyHeader::MessageReplyHeader(h)) => {
            let thread_id = if h.forum_topic {
                h.reply_to_top_id.or(h.reply_to_msg_id)
            } else {
                h.reply_to_top_id
            };
            (h.reply_to_msg_id, thread_id)
        }
        _ => (None, None),
    };

    let forward_from_id = msg.fwd_from.as_ref().and_then(|f| {
        let enums::MessageFwdHeader::MessageFwdHeader(h) = f;
        h.from_id.as_ref().map(peer_raw_user_id)
    });

    let (has_rich_message, rich_message, text) = match &msg.rich_message {
        Some(enums::RichMessage::RichMessage(rm)) => {
            let txt = if msg.message.is_empty() {
                flatten_rich_message_text(rm)
            } else {
                msg.message.clone()
            };
            (true, Some(parse_rich_message_data(rm)), txt)
        }
        None => (false, None, msg.message.clone()),
    };

    IncomingMessage {
        id: msg.id,
        chat_id,
        sender_id,
        text,
        date: msg.date,
        edit_date: msg.edit_date,
        outgoing: msg.out,
        chat_type,
        media,
        reply_to_message_id,
        message_thread_id,
        grouped_id: msg.grouped_id,
        forward_from_id,
        entities: msg.entities.clone().unwrap_or_default(),
        views: msg.views,
        has_spoiler,
        has_rich_message,
        rich_message,
        is_service: false,
        service_action: None,
        poll,
        via_bot_id: msg.via_bot_id,
        mentioned: msg.mentioned,
        command: None,
        args: String::new(),
        sender: None,
        chat: None,
    }
}

/// Converts a TL `types::MessageService` into an `IncomingMessage` with `is_service = true`.
pub fn service_message_from_tl(
    msg: &types::MessageService,
    peers: &HashMap<i64, PeerEntry>,
) -> IncomingMessage {
    let (chat_id, chat_type) = peer_to_marked_id(&msg.peer_id, peers);
    let sender_id = msg
        .from_id
        .as_ref()
        .map(peer_raw_user_id)
        .unwrap_or(chat_id);
    IncomingMessage {
        id: msg.id,
        chat_id,
        sender_id,
        text: String::new(),
        date: msg.date,
        edit_date: None,
        outgoing: msg.out,
        chat_type,
        media: None,
        reply_to_message_id: None,
        message_thread_id: None,
        grouped_id: None,
        forward_from_id: None,
        entities: Vec::new(),
        views: None,
        has_spoiler: false,
        has_rich_message: false,
                    rich_message: None,
        is_service: true,
        service_action: Some(format!("{:?}", msg.action)),
        poll: None,
        via_bot_id: None,
        mentioned: msg.mentioned,
        command: None,
        args: String::new(),
        sender: None,
        chat: None,
    }
}

/// Extracts all supported `IncomingEvent` variants from a single TL `enums::Update`.
pub fn extract_single_update(
    upd: &enums::Update,
    peers: &HashMap<i64, PeerEntry>,
    state: &mut UpdateState,
    res: &mut UpdateExtractionResult,
) {
    match upd {
        enums::Update::UpdateNewMessage(u) => {
            state.advance_pts(u.pts);
            match &u.message {
                enums::Message::Message(m) => {
                    let msg = message_from_tl(m, peers);
                    if state.mark_seen(msg.chat_id, msg.id) {
                        res.events.push(IncomingEvent::Message(msg));
                    }
                }
                enums::Message::MessageService(s) => {
                    let msg = service_message_from_tl(s, peers);
                    if state.mark_seen(msg.chat_id, msg.id) {
                        res.events.push(IncomingEvent::Message(msg));
                    }
                }
                enums::Message::MessageEmpty(_) => {}
            }
        }
        enums::Update::UpdateNewChannelMessage(u) => {
            match &u.message {
                enums::Message::Message(m) => {
                    let msg = message_from_tl(m, peers);
                    if let enums::Peer::PeerChannel(ch) = &m.peer_id {
                        state.advance_channel_pts(ch.channel_id, u.pts);
                    }
                    if state.mark_seen(msg.chat_id, msg.id) {
                        res.events.push(IncomingEvent::Message(msg));
                    }
                }
                enums::Message::MessageService(s) => {
                    let msg = service_message_from_tl(s, peers);
                    if let enums::Peer::PeerChannel(ch) = &s.peer_id {
                        state.advance_channel_pts(ch.channel_id, u.pts);
                    }
                    if state.mark_seen(msg.chat_id, msg.id) {
                        res.events.push(IncomingEvent::Message(msg));
                    }
                }
                enums::Message::MessageEmpty(_) => {}
            }
        }
        enums::Update::UpdateEditMessage(u) => {
            state.advance_pts(u.pts);
            if let enums::Message::Message(m) = &u.message {
                res.events
                    .push(IncomingEvent::EditedMessage(message_from_tl(m, peers)));
            }
        }
        enums::Update::UpdateEditChannelMessage(u) => {
            if let enums::Message::Message(m) = &u.message {
                if let enums::Peer::PeerChannel(ch) = &m.peer_id {
                    state.advance_channel_pts(ch.channel_id, u.pts);
                }
                res.events
                    .push(IncomingEvent::EditedMessage(message_from_tl(m, peers)));
            }
        }
        enums::Update::UpdateDeleteMessages(u) => {
            state.advance_pts(u.pts);
            res.events.push(IncomingEvent::DeletedMessages {
                chat_id: None,
                message_ids: u.messages.clone(),
            });
        }
        enums::Update::UpdateDeleteChannelMessages(u) => {
            state.advance_channel_pts(u.channel_id, u.pts);
            res.events.push(IncomingEvent::DeletedMessages {
                chat_id: Some(-1_000_000_000_000 - u.channel_id),
                message_ids: u.messages.clone(),
            });
        }
        enums::Update::UpdateBotCallbackQuery(cb) => {
            let (chat_id, chat_type) = peer_to_marked_id(&cb.peer, peers);
            let data = cb
                .data
                .as_ref()
                .map(|b| String::from_utf8_lossy(b).into_owned())
                .unwrap_or_default();
            res.events
                .push(IncomingEvent::CallbackQuery(IncomingCallbackQuery {
                    id: cb.query_id,
                    user_id: cb.user_id,
                    chat_id,
                    message_id: cb.msg_id,
                    data,
                    chat_type,
                    chat_instance: cb.chat_instance,
                    inline_message_id: None,
                }));
        }
        enums::Update::UpdateInlineBotCallbackQuery(cb) => {
            use gramrs_tl::Serializable;
            let data = cb
                .data
                .as_ref()
                .map(|b| String::from_utf8_lossy(b).into_owned())
                .unwrap_or_default();
            let mut inline_id = Vec::new();
            cb.msg_id.serialize(&mut inline_id);
            res.events
                .push(IncomingEvent::CallbackQuery(IncomingCallbackQuery {
                    id: cb.query_id,
                    user_id: cb.user_id,
                    chat_id: 0,
                    message_id: 0,
                    data,
                    chat_type: "inline".to_string(),
                    chat_instance: cb.chat_instance,
                    inline_message_id: Some(inline_id),
                }));
        }
        enums::Update::UpdateBotInlineQuery(iq) => {
            let chat_type = iq.peer_type.as_ref().map(|pt| format!("{pt:?}"));
            res.events
                .push(IncomingEvent::InlineQuery(IncomingInlineQuery {
                    id: iq.query_id,
                    user_id: iq.user_id,
                    query: iq.query.clone(),
                    offset: iq.offset.clone(),
                    chat_type,
                }));
        }
        enums::Update::UpdateBotInlineSend(is) => {
            use gramrs_tl::Serializable;
            let inline_message_id = is.msg_id.as_ref().map(|m| {
                let mut buf = Vec::new();
                m.serialize(&mut buf);
                buf
            });
            res.events.push(IncomingEvent::ChosenInlineResult(
                IncomingChosenInlineResult {
                    result_id: is.id.clone(),
                    user_id: is.user_id,
                    query: is.query.clone(),
                    inline_message_id,
                },
            ));
        }
        enums::Update::UpdateChatParticipant(cp) => {
            state.advance_qts(cp.qts);
            res.events.push(IncomingEvent::ChatMemberUpdated(
                IncomingChatMemberUpdated {
                    chat_id: -cp.chat_id,
                    actor_user_id: cp.actor_id,
                    user_id: cp.user_id,
                    date: cp.date,
                    old_status: cp.prev_participant.as_ref().map(chat_participant_status),
                    new_status: cp.new_participant.as_ref().map(chat_participant_status),
                },
            ));
        }
        enums::Update::UpdateChannelParticipant(cp) => {
            state.advance_qts(cp.qts);
            res.events.push(IncomingEvent::ChatMemberUpdated(
                IncomingChatMemberUpdated {
                    chat_id: -1_000_000_000_000 - cp.channel_id,
                    actor_user_id: cp.actor_id,
                    user_id: cp.user_id,
                    date: cp.date,
                    old_status: cp.prev_participant.as_ref().map(channel_participant_status),
                    new_status: cp.new_participant.as_ref().map(channel_participant_status),
                },
            ));
        }
        enums::Update::UpdateBotChatInviteRequester(jr) => {
            state.advance_qts(jr.qts);
            let (chat_id, _) = peer_to_marked_id(&jr.peer, peers);
            let invite_link = match &jr.invite {
                enums::ExportedChatInvite::ChatInviteExported(inv) => Some(inv.link.clone()),
                _ => None,
            };
            res.events
                .push(IncomingEvent::ChatJoinRequest(IncomingChatJoinRequest {
                    chat_id,
                    user_id: jr.user_id,
                    date: jr.date,
                    bio: jr.about.clone(),
                    invite_link,
                }));
        }
        enums::Update::UpdateBotMessageReaction(r) => {
            state.advance_qts(r.qts);
            let (chat_id, _) = peer_to_marked_id(&r.peer, peers);
            let user_id = Some(peer_raw_user_id(&r.actor));
            res.events
                .push(IncomingEvent::MessageReaction(IncomingMessageReaction {
                    chat_id,
                    message_id: r.msg_id,
                    user_id,
                    date: r.date,
                    old_reactions: r.old_reactions.iter().map(reaction_to_string).collect(),
                    new_reactions: r.new_reactions.iter().map(reaction_to_string).collect(),
                }));
        }
        enums::Update::UpdateMessagePoll(p) => {
            if let Some(enums::Poll::Poll(poll)) = &p.poll {
                let enums::PollResults::PollResults(results) = &p.results;
                res.events
                    .push(IncomingEvent::Poll(PollInfo::from_tl(poll, Some(results))));
            }
        }
        enums::Update::UpdateUserStatus(us) => {
            let (status, was_online) = match &us.status {
                enums::UserStatus::UserStatusOnline(_) => ("online".to_string(), None),
                enums::UserStatus::UserStatusOffline(o) => {
                    ("offline".to_string(), Some(o.was_online))
                }
                enums::UserStatus::UserStatusRecently(_) => ("recently".to_string(), None),
                enums::UserStatus::UserStatusLastWeek(_) => ("last_week".to_string(), None),
                enums::UserStatus::UserStatusLastMonth(_) => ("last_month".to_string(), None),
                enums::UserStatus::UserStatusEmpty => ("empty".to_string(), None),
            };
            res.events.push(IncomingEvent::UserStatus {
                user_id: us.user_id,
                status,
                was_online,
            });
        }
        enums::Update::UpdateLoginToken => {
            res.events.push(IncomingEvent::LoginToken);
        }
        enums::Update::UpdateBotPrecheckoutQuery(pq) => {
            res.events.push(IncomingEvent::PreCheckoutQuery(IncomingPreCheckoutQuery {
                id: pq.query_id,
                user_id: pq.user_id,
                currency: pq.currency.clone(),
                total_amount: pq.total_amount,
                payload: pq.payload.clone(),
                shipping_option_id: pq.shipping_option_id.clone(),
            }));
        }
        enums::Update::UpdateBotShippingQuery(sq) => {
            res.events.push(IncomingEvent::ShippingQuery(IncomingShippingQuery {
                id: sq.query_id,
                user_id: sq.user_id,
                payload: sq.payload.clone(),
            }));
        }
        enums::Update::UpdateBotBusinessConnect(bc) => {
            state.advance_qts(bc.qts);
            let enums::BotBusinessConnection::BotBusinessConnection(c) = &bc.connection;
            res.events.push(IncomingEvent::BusinessConnection(BusinessConnectionInfo {
                connection_id: c.connection_id.clone(),
                user_id: c.user_id,
                dc_id: c.dc_id,
                date: c.date,
                disabled: c.disabled,
            }));
        }
        enums::Update::UpdateBotNewBusinessMessage(bm) => {
            state.advance_qts(bm.qts);
            if let enums::Message::Message(msg) = &bm.message {
                res.events.push(IncomingEvent::BusinessMessage(message_from_tl(msg, peers)));
            }
        }
        enums::Update::UpdateBotEditBusinessMessage(bm) => {
            state.advance_qts(bm.qts);
            if let enums::Message::Message(msg) = &bm.message {
                res.events.push(IncomingEvent::EditedBusinessMessage(message_from_tl(msg, peers)));
            }
        }
        enums::Update::UpdateBotDeleteBusinessMessage(bm) => {
            state.advance_qts(bm.qts);
            let (chat_id, _) = peer_to_marked_id(&bm.peer, peers);
            res.events.push(IncomingEvent::DeletedBusinessMessages(
                IncomingDeletedBusinessMessages {
                    connection_id: bm.connection_id.clone(),
                    chat_id,
                    message_ids: bm.messages.clone(),
                },
            ));
        }
        enums::Update::UpdateStory(us) => {
            let (chat_id, _) = peer_to_marked_id(&us.peer, peers);
            if let enums::StoryItem::StoryItem(s) = &us.story {
                let mut m = extract_media_info(&s.media);
                if let Some(ref mut mi) = m {
                    mi.origin_chat_id = Some(chat_id);
                    mi.origin_message_id = Some(s.id);
                }
                res.events.push(IncomingEvent::Story(StoryInfo {
                    id: s.id,
                    chat_id,
                    from_id: s.from_id.as_ref().map(peer_raw_user_id),
                    date: s.date,
                    expire_date: s.expire_date,
                    caption: s.caption.clone(),
                    pinned: s.pinned,
                    public: s.public,
                    close_friends: s.close_friends,
                    contacts: s.contacts,
                    selected_contacts: s.selected_contacts,
                    noforwards: s.noforwards,
                    edited: s.edited,
                    outgoing: s.out,
                    views_count: None,
                    forwards_count: None,
                    reactions_count: None,
                    media: m,
                    albums: s.albums.clone().unwrap_or_default(),
                }));
            }
        }
        enums::Update::UpdateBotChatBoost(cb) => {
            state.advance_qts(cb.qts);
            let (chat_id, _) = peer_to_marked_id(&cb.peer, peers);
            let enums::Boost::Boost(b) = &cb.boost;
            res.events.push(IncomingEvent::ChatBoost(IncomingChatBoost {
                chat_id,
                boost: BoostInfo {
                    id: b.id.clone(),
                    user_id: b.user_id,
                    date: b.date,
                    expires: b.expires,
                    gift: b.gift,
                    giveaway: b.giveaway,
                    unclaimed: b.unclaimed,
                    giveaway_msg_id: b.giveaway_msg_id,
                    used_gift_slug: b.used_gift_slug.clone(),
                    multiplier: b.multiplier,
                    stars: b.stars,
                },
            }));
        }
        enums::Update::UpdateUserTyping(ut) => {
            if let enums::SendMessageAction::SendMessageStopDraftAction(stop) = &ut.action {
                res.events.push(IncomingEvent::StoppedMessageGeneration(
                    crate::types::StoppedMessageGenerationUpdate {
                        user_id: ut.user_id,
                        draft_id: stop.random_id,
                        top_msg_id: ut.top_msg_id,
                    },
                ));
            }
        }
        enums::Update::UpdateChannelTooLong(c) => {
            if let Some(pts) = c.pts {
                state.advance_channel_pts(c.channel_id, pts);
            }
            res.channels_too_long.push(c.channel_id);
        }
        _ => {}
    }
}

/// Extracts all events from a top-level `enums::Updates` container, updating `state` along the way.
pub fn extract_incoming_events(
    updates: &enums::Updates,
    peers: &HashMap<i64, PeerEntry>,
    self_id: i64,
    state: &mut UpdateState,
) -> UpdateExtractionResult {
    let mut res = UpdateExtractionResult::default();
    match updates {
        enums::Updates::UpdatesTooLong => {
            res.need_difference = true;
        }
        enums::Updates::UpdateShortMessage(m) => {
            state.advance_pts(m.pts);
            if m.date > state.date {
                state.date = m.date;
            }
            let chat_id = m.user_id;
            let sender_id = if m.out { self_id } else { m.user_id };
            if state.mark_seen(chat_id, m.id) {
                let reply_to_message_id = m.reply_to.as_ref().and_then(|r| match r {
                    enums::MessageReplyHeader::MessageReplyHeader(h) => h.reply_to_msg_id,
                    _ => None,
                });
                res.events.push(IncomingEvent::Message(IncomingMessage {
                    id: m.id,
                    chat_id,
                    sender_id,
                    text: m.message.clone(),
                    date: m.date,
                    edit_date: None,
                    outgoing: m.out,
                    chat_type: "private".to_string(),
                    media: None,
                    reply_to_message_id,
                    message_thread_id: None,
                    grouped_id: None,
                    forward_from_id: None,
                    entities: m.entities.clone().unwrap_or_default(),
                    views: None,
                    has_spoiler: false,
                    has_rich_message: false,
                    rich_message: None,
                    is_service: false,
                    service_action: None,
                    poll: None,
                    via_bot_id: m.via_bot_id,
                    mentioned: m.mentioned,
                    command: None,
                    args: String::new(),
                    sender: None,
                    chat: None,
                }));
            }
        }
        enums::Updates::UpdateShortChatMessage(m) => {
            state.advance_pts(m.pts);
            if m.date > state.date {
                state.date = m.date;
            }
            let chat_id = -m.chat_id;
            if state.mark_seen(chat_id, m.id) {
                let reply_to_message_id = m.reply_to.as_ref().and_then(|r| match r {
                    enums::MessageReplyHeader::MessageReplyHeader(h) => h.reply_to_msg_id,
                    _ => None,
                });
                res.events.push(IncomingEvent::Message(IncomingMessage {
                    id: m.id,
                    chat_id,
                    sender_id: m.from_id,
                    text: m.message.clone(),
                    date: m.date,
                    edit_date: None,
                    outgoing: m.out,
                    chat_type: "group".to_string(),
                    media: None,
                    reply_to_message_id,
                    message_thread_id: None,
                    grouped_id: None,
                    forward_from_id: None,
                    entities: m.entities.clone().unwrap_or_default(),
                    views: None,
                    has_spoiler: false,
                    has_rich_message: false,
                    rich_message: None,
                    is_service: false,
                    service_action: None,
                    poll: None,
                    via_bot_id: m.via_bot_id,
                    mentioned: m.mentioned,
                    command: None,
                    args: String::new(),
                    sender: None,
                    chat: None,
                }));
            }
        }
        enums::Updates::UpdateShort(s) => {
            if s.date > state.date {
                state.date = s.date;
            }
            extract_single_update(&s.update, peers, state, &mut res);
        }
        enums::Updates::Updates(u) => {
            if u.date > state.date {
                state.date = u.date;
            }
            if u.seq > state.seq {
                state.seq = u.seq;
            }
            for upd in &u.updates {
                extract_single_update(upd, peers, state, &mut res);
            }
        }
        enums::Updates::UpdatesCombined(u) => {
            if u.date > state.date {
                state.date = u.date;
            }
            if u.seq > state.seq {
                state.seq = u.seq;
            }
            for upd in &u.updates {
                extract_single_update(upd, peers, state, &mut res);
            }
        }
        enums::Updates::UpdateShortSentMessage(_) => {}
    }
    res
}


fn flatten_rich_text(rt: &enums::RichText, out: &mut String) {
    match rt {
        enums::RichText::TextPlain(t) => out.push_str(&t.text),
        enums::RichText::TextBold(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextItalic(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextUnderline(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextStrike(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextFixed(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextUrl(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextEmail(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextSubscript(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextSuperscript(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextMarked(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextPhone(t) => out.push_str(&t.phone),
        enums::RichText::TextAnchor(t) => flatten_rich_text(&t.text, out),
        enums::RichText::TextConcat(t) => {
            for item in &t.texts {
                flatten_rich_text(item, out);
            }
        }
        _ => {}
    }
}

fn flatten_page_blocks(blocks: &[enums::PageBlock], lines: &mut Vec<String>) {
    for block in blocks {
        match block {
            enums::PageBlock::PageBlockTitle(b) => push_rt(&b.text, lines),
            enums::PageBlock::PageBlockSubtitle(b) => push_rt(&b.text, lines),
            enums::PageBlock::PageBlockHeader(b) => push_rt(&b.text, lines),
            enums::PageBlock::PageBlockSubheader(b) => push_rt(&b.text, lines),
            enums::PageBlock::PageBlockKicker(b) => push_rt(&b.text, lines),
            enums::PageBlock::PageBlockParagraph(b) => push_rt(&b.text, lines),
            enums::PageBlock::PageBlockPreformatted(b) => push_rt(&b.text, lines),
            enums::PageBlock::PageBlockFooter(b) => push_rt(&b.text, lines),
            enums::PageBlock::PageBlockBlockquote(b) => push_rt(&b.text, lines),
            enums::PageBlock::PageBlockPullquote(b) => push_rt(&b.text, lines),
            enums::PageBlock::PageBlockDetails(b) => {
                push_rt(&b.title, lines);
                flatten_page_blocks(&b.blocks, lines);
            }
            enums::PageBlock::PageBlockList(b) => {
                for item in &b.items {
                    match item {
                        enums::PageListItem::PageListItemText(it) => push_rt(&it.text, lines),
                        enums::PageListItem::PageListItemBlocks(it) => flatten_page_blocks(&it.blocks, lines),
                    }
                }
            }
            enums::PageBlock::PageBlockOrderedList(b) => {
                for item in &b.items {
                    match item {
                        enums::PageListOrderedItem::PageListOrderedItemText(it) => push_rt(&it.text, lines),
                        enums::PageListOrderedItem::PageListOrderedItemBlocks(it) => flatten_page_blocks(&it.blocks, lines),
                    }
                }
            }
            enums::PageBlock::PageBlockTable(b) => {
                push_rt(&b.title, lines);
                for row in &b.rows {
                    let enums::PageTableRow::PageTableRow(r) = row;
                    let mut cells = Vec::new();
                    for cell in &r.cells {
                        let enums::PageTableCell::PageTableCell(c) = cell;
                        if let Some(ref rt) = c.text {
                            let mut s = String::new();
                            flatten_rich_text(rt, &mut s);
                            if !s.is_empty() {
                                cells.push(s);
                            }
                        }
                    }
                    if !cells.is_empty() {
                        lines.push(cells.join(" | "));
                    }
                }
            }
            _ => {}
        }
    }
}

fn push_rt(rt: &enums::RichText, lines: &mut Vec<String>) {
    let mut s = String::new();
    flatten_rich_text(rt, &mut s);
    let trimmed = s.trim();
    if !trimmed.is_empty() {
        lines.push(trimmed.to_string());
    }
}

fn flatten_rich_message_text(rm: &types::RichMessage) -> String {
    let mut lines = Vec::new();
    flatten_page_blocks(&rm.blocks, &mut lines);
    lines.join("\n")
}


fn rich_text_to_string(rt: &enums::RichText) -> String {
    let mut s = String::new();
    flatten_rich_text(rt, &mut s);
    s
}

fn parse_page_block_data(block: &enums::PageBlock) -> crate::types::RichBlockData {
    use crate::types::{RichBlockData, RichListItemData};
    let mut d = RichBlockData::default();
    match block {
        enums::PageBlock::PageBlockHeading1(b) => { d.kind = "heading1".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockHeading2(b) => { d.kind = "heading2".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockHeading3(b) => { d.kind = "heading3".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockHeading4(b) => { d.kind = "heading4".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockHeading5(b) => { d.kind = "heading5".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockHeading6(b) => { d.kind = "heading6".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockTitle(b) => { d.kind = "title".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockSubtitle(b) => { d.kind = "subtitle".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockHeader(b) => { d.kind = "header".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockSubheader(b) => { d.kind = "subheader".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockKicker(b) => { d.kind = "kicker".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockParagraph(b) => { d.kind = "paragraph".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockPreformatted(b) => {
            d.kind = "code".into();
            d.text = Some(rich_text_to_string(&b.text));
            if !b.language.is_empty() {
                d.language = Some(b.language.clone());
            }
        }
        enums::PageBlock::PageBlockMath(b) => { d.kind = "math".into(); d.text = Some(b.source.clone()); }
        enums::PageBlock::PageBlockThinking(b) => { d.kind = "thinking".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockFooter(b) => { d.kind = "footer".into(); d.text = Some(rich_text_to_string(&b.text)); }
        enums::PageBlock::PageBlockDivider => { d.kind = "divider".into(); }
        enums::PageBlock::PageBlockBlockquote(b) => {
            d.kind = "blockquote".into();
            d.collapsed = b.collapsed;
            d.text = Some(rich_text_to_string(&b.text));
            let cap = rich_text_to_string(&b.caption);
            if !cap.is_empty() { d.title = Some(cap); }
        }
        enums::PageBlock::PageBlockBlockquoteBlocks(b) => {
            d.kind = "blockquote".into();
            d.collapsed = b.collapsed;
            d.blocks = b.blocks.iter().map(parse_page_block_data).collect();
            let cap = rich_text_to_string(&b.caption);
            if !cap.is_empty() { d.title = Some(cap); }
        }
        enums::PageBlock::PageBlockPullquote(b) => {
            d.kind = "pullquote".into();
            d.text = Some(rich_text_to_string(&b.text));
            let cap = rich_text_to_string(&b.caption);
            if !cap.is_empty() { d.title = Some(cap); }
        }
        enums::PageBlock::PageBlockDetails(b) => {
            d.kind = "details".into();
            d.open = b.open;
            d.title = Some(rich_text_to_string(&b.title));
            d.blocks = b.blocks.iter().map(parse_page_block_data).collect();
        }
        enums::PageBlock::PageBlockList(b) => {
            d.kind = "list".into();
            for item in &b.items {
                match item {
                    enums::PageListItem::PageListItemText(it) => {
                        d.items.push(RichListItemData {
                            text: rich_text_to_string(&it.text),
                            checkbox: it.checkbox,
                            checked: it.checked,
                        });
                    }
                    enums::PageListItem::PageListItemBlocks(it) => {
                        let mut lines = Vec::new();
                        flatten_page_blocks(&it.blocks, &mut lines);
                        d.items.push(RichListItemData {
                            text: lines.join("\n"),
                            checkbox: it.checkbox,
                            checked: it.checked,
                        });
                    }
                }
            }
        }
        enums::PageBlock::PageBlockOrderedList(b) => {
            d.kind = "ordered_list".into();
            for item in &b.items {
                match item {
                    enums::PageListOrderedItem::PageListOrderedItemText(it) => {
                        d.items.push(RichListItemData {
                            text: rich_text_to_string(&it.text),
                            checkbox: it.checkbox,
                            checked: it.checked,
                        });
                    }
                    enums::PageListOrderedItem::PageListOrderedItemBlocks(it) => {
                        let mut lines = Vec::new();
                        flatten_page_blocks(&it.blocks, &mut lines);
                        d.items.push(RichListItemData {
                            text: lines.join("\n"),
                            checkbox: it.checkbox,
                            checked: it.checked,
                        });
                    }
                }
            }
        }
        enums::PageBlock::PageBlockTable(b) => {
            d.kind = "table".into();
            d.bordered = b.bordered;
            d.striped = b.striped;
            d.compact = b.compact;
            let title = rich_text_to_string(&b.title);
            if !title.is_empty() { d.title = Some(title); }
            for row in &b.rows {
                let enums::PageTableRow::PageTableRow(r) = row;
                let mut cells = Vec::with_capacity(r.cells.len());
                for cell in &r.cells {
                    let enums::PageTableCell::PageTableCell(c) = cell;
                    cells.push(c.text.as_ref().map(rich_text_to_string).unwrap_or_default());
                }
                d.rows.push(cells);
            }
        }
        enums::PageBlock::PageBlockPhoto(b) => { d.kind = "photo".into(); d.photo_id = Some(b.photo_id); }
        enums::PageBlock::PageBlockVideo(b) => { d.kind = "video".into(); d.video_id = Some(b.video_id); }
        enums::PageBlock::PageBlockAudio(b) => { d.kind = "audio".into(); d.audio_id = Some(b.audio_id); }
        enums::PageBlock::PageBlockDocument(b) => { d.kind = "document".into(); d.document_id = Some(b.document_id); }
        enums::PageBlock::PageBlockCollage(b) => {
            d.kind = "collage".into();
            d.blocks = b.items.iter().map(parse_page_block_data).collect();
        }
        enums::PageBlock::PageBlockSlideshow(b) => {
            d.kind = "slideshow".into();
            d.blocks = b.items.iter().map(parse_page_block_data).collect();
        }
        enums::PageBlock::PageBlockMap(b) => {
            d.kind = "map".into();
            d.zoom = Some(b.zoom);
            if let enums::GeoPoint::GeoPoint(g) = &b.geo {
                d.lat = Some(g.lat);
                d.long = Some(g.long);
            }
        }
        _ => { d.kind = "unsupported".into(); }
    }
    d
}

fn parse_rich_message_data(r: &types::RichMessage) -> crate::types::RichMessageData {
    crate::types::RichMessageData {
        rtl: r.rtl,
        part: r.part,
        blocks: r.blocks.iter().map(parse_page_block_data).collect(),
    }
}
