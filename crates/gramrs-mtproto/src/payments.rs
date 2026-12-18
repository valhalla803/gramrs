use gramrs_tl::{enums, functions, types};
use rand::RngExt;

use crate::client::TelegramClient;
use crate::errors::{GramError, GramResult};
use crate::types::{
    BoostInfo, BoostsStatusInfo, GiftCodeInfo, MyBoostInfo, PeerRef, SavedStarGiftInfo,
    StarGiftInfo, StarsBalanceInfo, StarsTransactionInfo,
};

fn peer_id_from_tl(peer: &enums::Peer) -> i64 {
    match peer {
        enums::Peer::PeerUser(u) => u.user_id,
        enums::Peer::PeerChat(c) => -c.chat_id,
        enums::Peer::PeerChannel(ch) => -1_000_000_000_000 - ch.channel_id,
    }
}

fn stars_amount_from_tl(amt: &enums::StarsAmount) -> StarsBalanceInfo {
    match amt {
        enums::StarsAmount::StarsAmount(s) => StarsBalanceInfo {
            amount: s.amount,
            nanos: s.nanos,
            is_ton: false,
        },
        enums::StarsAmount::StarsTonAmount(t) => StarsBalanceInfo {
            amount: t.amount,
            nanos: 0,
            is_ton: true,
        },
    }
}

fn star_gift_from_tl(g: &enums::StarGift) -> StarGiftInfo {
    match g {
        enums::StarGift::StarGift(s) => {
            let doc_id = match &s.sticker {
                enums::Document::Document(d) => Some(d.id),
                enums::Document::DocumentEmpty(d) => Some(d.id),
            };
            StarGiftInfo {
                id: s.id,
                title: s.title.clone(),
                stars: s.stars,
                convert_stars: s.convert_stars,
                upgrade_stars: s.upgrade_stars,
                limited: s.limited,
                sold_out: s.sold_out,
                birthday: s.birthday,
                require_premium: s.require_premium,
                availability_remains: s.availability_remains,
                availability_total: s.availability_total,
                is_unique: false,
                slug: None,
                num: None,
                sticker_document_id: doc_id,
            }
        }
        enums::StarGift::StarGiftUnique(u) => StarGiftInfo {
            id: u.id,
            title: Some(u.title.clone()),
            stars: 0,
            convert_stars: 0,
            upgrade_stars: None,
            limited: true,
            sold_out: true,
            birthday: false,
            require_premium: u.require_premium,
            availability_remains: Some(u.availability_total - u.availability_issued),
            availability_total: Some(u.availability_total),
            is_unique: true,
            slug: Some(u.slug.clone()),
            num: Some(u.num),
            sticker_document_id: None,
        },
    }
}

fn saved_gift_from_tl(s: &enums::SavedStarGift) -> SavedStarGiftInfo {
    let enums::SavedStarGift::SavedStarGift(g) = s;
    let message = g.message.as_ref().map(|m| {
        let enums::TextWithEntities::TextWithEntities(t) = m;
        t.text.clone()
    });
    SavedStarGiftInfo {
        gift: star_gift_from_tl(&g.gift),
        from_id: g.from_id.as_ref().map(peer_id_from_tl),
        date: g.date,
        msg_id: g.msg_id,
        saved_id: g.saved_id,
        message,
        name_hidden: g.name_hidden,
        unsaved: g.unsaved,
        refunded: g.refunded,
        can_upgrade: g.can_upgrade,
        pinned_to_top: g.pinned_to_top,
        convert_stars: g.convert_stars,
        upgrade_stars: g.upgrade_stars,
        transfer_stars: g.transfer_stars,
    }
}

impl TelegramClient {
    async fn resolve_input_saved_gift(
        &self,
        msg_id: Option<i32>,
        chat: Option<&PeerRef>,
        saved_id: Option<i64>,
        slug: Option<&str>,
    ) -> GramResult<enums::InputSavedStarGift> {
        if let Some(sl) = slug {
            return Ok(enums::InputSavedStarGift::InputSavedStarGiftSlug(Box::new(
                types::InputSavedStarGiftSlug {
                    slug: sl.to_string(),
                },
            )));
        }
        if let (Some(ch), Some(sid)) = (chat, saved_id) {
            let peer = self.resolve_peer_ref(ch).await?;
            return Ok(enums::InputSavedStarGift::InputSavedStarGiftChat(Box::new(
                types::InputSavedStarGiftChat {
                    peer,
                    saved_id: sid,
                },
            )));
        }
        if let Some(mid) = msg_id {
            return Ok(enums::InputSavedStarGift::InputSavedStarGiftUser(Box::new(
                types::InputSavedStarGiftUser { msg_id: mid },
            )));
        }
        Err(GramError::InvalidArgument(
            "provide msg_id, (chat + saved_id), or slug to identify a Star Gift".to_string(),
        ))
    }

    /// Returns the Telegram Stars (or TON) balance for `peer` (default `"me"`).
    pub async fn get_stars_balance(
        &self,
        peer: &PeerRef,
        ton: bool,
    ) -> GramResult<StarsBalanceInfo> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::payments::GetStarsStatus {
                ton,
                peer: input_peer,
            })
            .await?;
        let enums::payments::StarsStatus::StarsStatus(st) = res;
        self.cache_users_and_chats(&st.users, &st.chats).await;
        Ok(stars_amount_from_tl(&st.balance))
    }

    /// Retrieves Telegram Stars (or TON) transaction history for `peer`.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_stars_transactions(
        &self,
        peer: &PeerRef,
        inbound: bool,
        outbound: bool,
        ascending: bool,
        ton: bool,
        offset: &str,
        limit: i32,
    ) -> GramResult<Vec<StarsTransactionInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::payments::GetStarsTransactions {
                inbound,
                outbound,
                ascending,
                ton,
                subscription_id: None,
                peer: input_peer,
                offset: offset.to_string(),
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::payments::StarsStatus::StarsStatus(st) = res;
        self.cache_users_and_chats(&st.users, &st.chats).await;

        let history = st.history.unwrap_or_default();
        Ok(history
            .into_iter()
            .map(|tx| {
                let enums::StarsTransaction::StarsTransaction(t) = tx;
                let amt = stars_amount_from_tl(&t.amount);
                let (peer_type, peer_id) = match &t.peer {
                    enums::StarsTransactionPeer::StarsTransactionPeer(p) => {
                        ("peer".to_string(), Some(peer_id_from_tl(&p.peer)))
                    }
                    enums::StarsTransactionPeer::StarsTransactionPeerAppStore => {
                        ("app_store".to_string(), None)
                    }
                    enums::StarsTransactionPeer::StarsTransactionPeerPlayMarket => {
                        ("play_market".to_string(), None)
                    }
                    enums::StarsTransactionPeer::StarsTransactionPeerPremiumBot => {
                        ("premium_bot".to_string(), None)
                    }
                    enums::StarsTransactionPeer::StarsTransactionPeerFragment => {
                        ("fragment".to_string(), None)
                    }
                    enums::StarsTransactionPeer::StarsTransactionPeerAds => {
                        ("ads".to_string(), None)
                    }
                    enums::StarsTransactionPeer::StarsTransactionPeerAPI => {
                        ("api".to_string(), None)
                    }
                    enums::StarsTransactionPeer::StarsTransactionPeerUnsupported => {
                        ("unsupported".to_string(), None)
                    }
                };
                StarsTransactionInfo {
                    id: t.id,
                    amount: amt.amount,
                    nanos: amt.nanos,
                    is_ton: amt.is_ton,
                    date: t.date,
                    peer_type,
                    peer_id,
                    title: t.title,
                    description: t.description,
                    msg_id: t.msg_id,
                    refund: t.refund,
                    pending: t.pending,
                    failed: t.failed,
                    is_gift: t.gift,
                    is_reaction: t.reaction,
                    is_stargift_upgrade: t.stargift_upgrade,
                }
            })
            .collect())
    }

    /// Refunds a Telegram Stars payment by `charge_id` for a given user.
    pub async fn refund_star_payment(&self, user: &PeerRef, charge_id: &str) -> GramResult<bool> {
        let user_id = self.resolve_input_user(user).await?;
        let updates = self
            .invoke_typed(&functions::payments::RefundStarsCharge {
                user_id,
                charge_id: charge_id.to_string(),
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Lists all available Star Gifts in the Telegram catalog.
    pub async fn get_available_gifts(&self) -> GramResult<Vec<StarGiftInfo>> {
        let res = self
            .invoke_typed(&functions::payments::GetStarGifts { hash: 0 })
            .await?;
        match res {
            enums::payments::StarGifts::StarGifts(g) => {
                self.cache_users_and_chats(&g.users, &g.chats).await;
                Ok(g.gifts.iter().map(star_gift_from_tl).collect())
            }
            enums::payments::StarGifts::StarGiftsNotModified => Ok(Vec::new()),
        }
    }

    /// Lists saved Star Gifts received by a user or channel.
    pub async fn get_chat_gifts(
        &self,
        peer: &PeerRef,
        offset: &str,
        limit: i32,
    ) -> GramResult<Vec<SavedStarGiftInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::payments::GetSavedStarGifts {
                exclude_unsaved: false,
                exclude_saved: false,
                exclude_unlimited: false,
                exclude_unique: false,
                sort_by_value: false,
                exclude_upgradable: false,
                exclude_unupgradable: false,
                peer_color_available: false,
                exclude_hosted: false,
                peer: input_peer,
                collection_id: None,
                offset: offset.to_string(),
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::payments::SavedStarGifts::SavedStarGifts(sg) = res;
        self.cache_users_and_chats(&sg.users, &sg.chats).await;
        Ok(sg.gifts.iter().map(saved_gift_from_tl).collect())
    }

    /// Shows or hides a received Star Gift on the profile (`unsave = true` hides it).
    pub async fn save_gift(
        &self,
        unsave: bool,
        msg_id: Option<i32>,
        chat: Option<&PeerRef>,
        saved_id: Option<i64>,
        slug: Option<&str>,
    ) -> GramResult<bool> {
        let stargift = self
            .resolve_input_saved_gift(msg_id, chat, saved_id, slug)
            .await?;
        self.invoke_typed(&functions::payments::SaveStarGift { unsave, stargift })
            .await
    }

    /// Converts a received Star Gift into Telegram Stars.
    pub async fn convert_gift_to_stars(
        &self,
        msg_id: Option<i32>,
        chat: Option<&PeerRef>,
        saved_id: Option<i64>,
        slug: Option<&str>,
    ) -> GramResult<bool> {
        let stargift = self
            .resolve_input_saved_gift(msg_id, chat, saved_id, slug)
            .await?;
        self.invoke_typed(&functions::payments::ConvertStarGift { stargift })
            .await
    }

    /// Upgrades a regular Star Gift to a Collectible/Unique Star Gift.
    pub async fn upgrade_gift(
        &self,
        keep_original_details: bool,
        msg_id: Option<i32>,
        chat: Option<&PeerRef>,
        saved_id: Option<i64>,
        slug: Option<&str>,
    ) -> GramResult<bool> {
        let stargift = self
            .resolve_input_saved_gift(msg_id, chat, saved_id, slug)
            .await?;
        let updates = self
            .invoke_typed(&functions::payments::UpgradeStarGift {
                keep_original_details,
                stargift,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Transfers a Unique/Collectible Star Gift to another peer.
    pub async fn transfer_gift(
        &self,
        to_peer: &PeerRef,
        msg_id: Option<i32>,
        chat: Option<&PeerRef>,
        saved_id: Option<i64>,
        slug: Option<&str>,
    ) -> GramResult<bool> {
        let stargift = self
            .resolve_input_saved_gift(msg_id, chat, saved_id, slug)
            .await?;
        let to_id = self.resolve_peer_ref(to_peer).await?;
        let updates = self
            .invoke_typed(&functions::payments::TransferStarGift { stargift, to_id })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Inspects a Telegram Premium gift code by `slug`.
    pub async fn check_gift_code(&self, slug: &str) -> GramResult<GiftCodeInfo> {
        let res = self
            .invoke_typed(&functions::payments::CheckGiftCode {
                slug: slug.to_string(),
            })
            .await?;
        let enums::payments::CheckedGiftCode::CheckedGiftCode(c) = res;
        self.cache_users_and_chats(&c.users, &c.chats).await;
        Ok(GiftCodeInfo {
            slug: slug.to_string(),
            via_giveaway: c.via_giveaway,
            from_id: c.from_id.as_ref().map(peer_id_from_tl),
            to_id: c.to_id,
            giveaway_msg_id: c.giveaway_msg_id,
            date: c.date,
            days: c.days,
            used_date: c.used_date,
        })
    }

    /// Redeems a Telegram Premium gift code by `slug`.
    pub async fn apply_gift_code(&self, slug: &str) -> GramResult<bool> {
        let updates = self
            .invoke_typed(&functions::payments::ApplyGiftCode {
                slug: slug.to_string(),
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Applies one or more Premium boost slots to a channel or supergroup.
    pub async fn apply_boost(
        &self,
        peer: &PeerRef,
        slots: Option<Vec<i32>>,
    ) -> GramResult<Vec<MyBoostInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::premium::ApplyBoost {
                slots,
                peer: input_peer,
            })
            .await?;
        let enums::premium::MyBoosts::MyBoosts(mb) = res;
        self.cache_users_and_chats(&mb.users, &mb.chats).await;
        Ok(mb
            .my_boosts
            .into_iter()
            .map(|b| {
                let enums::MyBoost::MyBoost(x) = b;
                MyBoostInfo {
                    slot: x.slot,
                    peer_id: x.peer.as_ref().map(peer_id_from_tl),
                    date: x.date,
                    expires: x.expires,
                    cooldown_until_date: x.cooldown_until_date,
                }
            })
            .collect())
    }

    /// Returns the current user's active Premium boost slots.
    pub async fn get_my_boosts(&self) -> GramResult<Vec<MyBoostInfo>> {
        let res = self.invoke_typed(&functions::premium::GetMyBoosts {}).await?;
        let enums::premium::MyBoosts::MyBoosts(mb) = res;
        self.cache_users_and_chats(&mb.users, &mb.chats).await;
        Ok(mb
            .my_boosts
            .into_iter()
            .map(|b| {
                let enums::MyBoost::MyBoost(x) = b;
                MyBoostInfo {
                    slot: x.slot,
                    peer_id: x.peer.as_ref().map(peer_id_from_tl),
                    date: x.date,
                    expires: x.expires,
                    cooldown_until_date: x.cooldown_until_date,
                }
            })
            .collect())
    }

    /// Gets the boost level and progress of a channel or supergroup.
    pub async fn get_boosts_status(&self, peer: &PeerRef) -> GramResult<BoostsStatusInfo> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::premium::GetBoostsStatus { peer: input_peer })
            .await?;
        let enums::premium::BoostsStatus::BoostsStatus(s) = res;
        Ok(BoostsStatusInfo {
            my_boost: s.my_boost,
            level: s.level,
            current_level_boosts: s.current_level_boosts,
            boosts: s.boosts,
            gift_boosts: s.gift_boosts,
            next_level_boosts: s.next_level_boosts,
            boost_url: s.boost_url,
            my_boost_slots: s.my_boost_slots.unwrap_or_default(),
        })
    }

    /// Lists active boosts applied to a channel or supergroup.
    pub async fn get_boosts(
        &self,
        peer: &PeerRef,
        gifts_only: bool,
        offset: &str,
        limit: i32,
    ) -> GramResult<Vec<BoostInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::premium::GetBoostsList {
                gifts: gifts_only,
                peer: input_peer,
                offset: offset.to_string(),
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::premium::BoostsList::BoostsList(bl) = res;
        self.cache_users_and_chats(&bl.users, &[]).await;
        Ok(bl
            .boosts
            .into_iter()
            .map(|b| {
                let enums::Boost::Boost(x) = b;
                BoostInfo {
                    id: x.id,
                    user_id: x.user_id,
                    date: x.date,
                    expires: x.expires,
                    gift: x.gift,
                    giveaway: x.giveaway,
                    unclaimed: x.unclaimed,
                    giveaway_msg_id: x.giveaway_msg_id,
                    used_gift_slug: x.used_gift_slug,
                    multiplier: x.multiplier,
                    stars: x.stars,
                }
            })
            .collect())
    }

    /// Sends a paid Telegram Stars reaction to a channel post.
    pub async fn send_paid_reaction(
        &self,
        peer: &PeerRef,
        msg_id: i32,
        count: i32,
        anonymous: bool,
    ) -> GramResult<bool> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let random_id: i64 = rand::rng().random();
        let privacy = if anonymous {
            Some(enums::PaidReactionPrivacy::PaidReactionPrivacyAnonymous)
        } else {
            Some(enums::PaidReactionPrivacy::PaidReactionPrivacyDefault)
        };
        let updates = self
            .invoke_typed(&functions::messages::SendPaidReaction {
                peer: input_peer,
                msg_id,
                count: count.max(1),
                random_id,
                private: privacy,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Returns Layer 222 paid messages Stars revenue from a user.
    pub async fn get_paid_messages_revenue(
        &self,
        user: &PeerRef,
        parent_peer: Option<&PeerRef>,
    ) -> GramResult<i64> {
        let user_id = self.resolve_input_user(user).await?;
        let parent = match parent_peer {
            Some(p) => Some(self.resolve_peer_ref(p).await?),
            None => None,
        };
        let res = self
            .invoke_typed(&functions::account::GetPaidMessagesRevenue {
                parent_peer: parent,
                user_id,
            })
            .await?;
        let enums::account::PaidMessagesRevenue::PaidMessagesRevenue(r) = res;
        Ok(r.stars_amount)
    }
}
