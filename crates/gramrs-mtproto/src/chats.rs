use std::collections::HashMap;

use gramrs_tl::{enums, functions, types};

use crate::client::TelegramClient;
use crate::errors::{GramError, GramResult};
use crate::types::{
    ChatInfo, ChatMemberInfo, ChatPermissions, ChatPrivileges, DialogInfo, ForumTopicInfo,
    InviteLinkInfo, PeerRef, UserInfo,
};

fn build_user_map(users: &[enums::User]) -> HashMap<i64, UserInfo> {
    let mut map = HashMap::with_capacity(users.len());
    for u in users {
        if let enums::User::User(user) = u {
            map.insert(user.id, UserInfo::from_tl(user));
        }
    }
    map
}

fn channel_participant_to_member(
    p: &enums::ChannelParticipant,
    users: &HashMap<i64, UserInfo>,
) -> Option<ChatMemberInfo> {
    let user_or_default = |uid: i64| {
        users.get(&uid).cloned().unwrap_or(UserInfo {
            id: uid,
            ..Default::default()
        })
    };
    match p {
        enums::ChannelParticipant::ChannelParticipant(cp) => Some(ChatMemberInfo {
            user: user_or_default(cp.user_id),
            status: "member".to_string(),
            custom_title: None,
            until_date: None,
            joined_date: Some(cp.date),
            permissions: None,
            privileges: None,
        }),
        enums::ChannelParticipant::ChannelParticipantSelf(cp) => Some(ChatMemberInfo {
            user: user_or_default(cp.user_id),
            status: "member".to_string(),
            custom_title: None,
            until_date: None,
            joined_date: Some(cp.date),
            permissions: None,
            privileges: None,
        }),
        enums::ChannelParticipant::ChannelParticipantCreator(cp) => {
            let enums::ChatAdminRights::ChatAdminRights(r) = &cp.admin_rights;
            Some(ChatMemberInfo {
                user: user_or_default(cp.user_id),
                status: "owner".to_string(),
                custom_title: cp.rank.clone(),
                until_date: None,
                joined_date: None,
                permissions: None,
                privileges: Some(ChatPrivileges::from_tl_admin_rights(r)),
            })
        }
        enums::ChannelParticipant::ChannelParticipantAdmin(cp) => {
            let enums::ChatAdminRights::ChatAdminRights(r) = &cp.admin_rights;
            Some(ChatMemberInfo {
                user: user_or_default(cp.user_id),
                status: "administrator".to_string(),
                custom_title: cp.rank.clone(),
                until_date: None,
                joined_date: Some(cp.date),
                permissions: None,
                privileges: Some(ChatPrivileges::from_tl_admin_rights(r)),
            })
        }
        enums::ChannelParticipant::ChannelParticipantBanned(cp) => {
            let uid = match &cp.peer {
                enums::Peer::PeerUser(u) => u.user_id,
                _ => return None,
            };
            let enums::ChatBannedRights::ChatBannedRights(r) = &cp.banned_rights;
            let status = if r.view_messages || cp.left {
                "banned"
            } else {
                "restricted"
            };
            Some(ChatMemberInfo {
                user: user_or_default(uid),
                status: status.to_string(),
                custom_title: None,
                until_date: Some(r.until_date),
                joined_date: Some(cp.date),
                permissions: Some(ChatPermissions::from_tl_banned_rights(r)),
                privileges: None,
            })
        }
        enums::ChannelParticipant::ChannelParticipantLeft(cp) => {
            let uid = match &cp.peer {
                enums::Peer::PeerUser(u) => u.user_id,
                _ => return None,
            };
            Some(ChatMemberInfo {
                user: user_or_default(uid),
                status: "left".to_string(),
                custom_title: None,
                until_date: None,
                joined_date: None,
                permissions: None,
                privileges: None,
            })
        }
    }
}

fn parse_members_filter(filter: &str, query: &str) -> enums::ChannelParticipantsFilter {
    match filter.trim().to_ascii_lowercase().as_str() {
        "administrators" | "admins" => {
            enums::ChannelParticipantsFilter::ChannelParticipantsAdmins
        }
        "kicked" | "banned" => enums::ChannelParticipantsFilter::ChannelParticipantsKicked(
            Box::new(types::ChannelParticipantsKicked {
                q: query.to_string(),
            }),
        ),
        "restricted" => enums::ChannelParticipantsFilter::ChannelParticipantsBanned(Box::new(
            types::ChannelParticipantsBanned {
                q: query.to_string(),
            },
        )),
        "bots" => enums::ChannelParticipantsFilter::ChannelParticipantsBots,
        "search" => enums::ChannelParticipantsFilter::ChannelParticipantsSearch(Box::new(
            types::ChannelParticipantsSearch {
                q: query.to_string(),
            },
        )),
        _ => enums::ChannelParticipantsFilter::ChannelParticipantsRecent,
    }
}

fn exported_invite_to_info(inv: &enums::ExportedChatInvite) -> GramResult<InviteLinkInfo> {
    match inv {
        enums::ExportedChatInvite::ChatInviteExported(e) => Ok(InviteLinkInfo {
            invite_link: e.link.clone(),
            title: e.title.clone(),
            expire_date: e.expire_date,
            usage_limit: e.usage_limit,
            usage: e.usage,
            creates_join_request: e.request_needed,
            is_revoked: e.revoked,
            is_primary: e.permanent,
        }),
        _ => Err(GramError::Protocol(
            "unexpected ExportedChatInvite variant".to_string(),
        )),
    }
}

impl TelegramClient {
    /// Fetches detailed information about a user, group, supergroup, or channel.
    pub async fn get_chat(&self, chat: &PeerRef) -> GramResult<ChatInfo> {
        let peer = self.resolve_peer_ref(chat).await?;
        match peer {
            enums::InputPeer::InputPeerChannel(ch) => {
                let resp = self
                    .invoke_typed(&functions::channels::GetFullChannel {
                        channel: enums::InputChannel::InputChannel(Box::new(types::InputChannel {
                            channel_id: ch.channel_id,
                            access_hash: ch.access_hash,
                        })),
                    })
                    .await?;
                let enums::messages::ChatFull::ChatFull(cf) = resp;
                self.cache_users_and_chats(&cf.users, &cf.chats).await;
                let mut info = cf
                    .chats
                    .iter()
                    .find_map(|c| match c {
                        enums::Chat::Channel(channel) if channel.id == ch.channel_id => {
                            Some(ChatInfo::from_tl_channel(channel))
                        }
                        _ => None,
                    })
                    .ok_or_else(|| GramError::PeerIdInvalid("channel not returned".to_string()))?;
                if let enums::ChatFull::ChannelFull(full) = &cf.full_chat {
                    info.description = Some(full.about.clone());
                    if full.participants_count.is_some() {
                        info.members_count = full.participants_count;
                    }
                }
                Ok(info)
            }
            enums::InputPeer::InputPeerChat(c) => {
                let resp = self
                    .invoke_typed(&functions::messages::GetFullChat { chat_id: c.chat_id })
                    .await?;
                let enums::messages::ChatFull::ChatFull(cf) = resp;
                self.cache_users_and_chats(&cf.users, &cf.chats).await;
                let mut info = cf
                    .chats
                    .iter()
                    .find_map(|ch| match ch {
                        enums::Chat::Chat(group) if group.id == c.chat_id => {
                            Some(ChatInfo::from_tl_chat(group))
                        }
                        _ => None,
                    })
                    .ok_or_else(|| GramError::PeerIdInvalid("chat not returned".to_string()))?;
                if let enums::ChatFull::ChatFull(full) = &cf.full_chat {
                    info.description = Some(full.about.clone());
                }
                Ok(info)
            }
            enums::InputPeer::InputPeerUser(_) | enums::InputPeer::InputPeerSelf => {
                let input_user = self.resolve_input_user(chat).await?;
                let users = self
                    .invoke_typed(&functions::users::GetUsers {
                        id: vec![input_user],
                    })
                    .await?;
                self.cache_users_and_chats(&users, &[]).await;
                users
                    .iter()
                    .find_map(|u| match u {
                        enums::User::User(user) => Some(ChatInfo::from_tl_user(user)),
                        _ => None,
                    })
                    .ok_or_else(|| GramError::PeerIdInvalid("user not returned".to_string()))
            }
            _ => Err(GramError::PeerIdInvalid("unsupported peer type".to_string())),
        }
    }

    /// Lists dialogs (chats) in the account.
    pub async fn get_dialogs(
        &self,
        limit: i32,
        offset_date: i32,
        folder_id: Option<i32>,
    ) -> GramResult<Vec<DialogInfo>> {
        let resp = self
            .invoke_typed(&functions::messages::GetDialogs {
                exclude_pinned: false,
                folder_id,
                offset_date,
                offset_id: 0,
                offset_peer: enums::InputPeer::InputPeerEmpty,
                limit: limit.clamp(1, 100),
                hash: 0,
            })
            .await?;

        let (dialogs, chats, users) = match resp {
            enums::messages::Dialogs::Dialogs(d) => (d.dialogs, d.chats, d.users),
            enums::messages::Dialogs::DialogsSlice(d) => (d.dialogs, d.chats, d.users),
            enums::messages::Dialogs::DialogsNotModified(_) => return Ok(Vec::new()),
        };
        self.cache_users_and_chats(&users, &chats).await;

        let mut chat_map: HashMap<i64, ChatInfo> = HashMap::new();
        for u in &users {
            if let enums::User::User(user) = u {
                chat_map.insert(user.id, ChatInfo::from_tl_user(user));
            }
        }
        for c in &chats {
            match c {
                enums::Chat::Chat(g) => {
                    chat_map.insert(-g.id, ChatInfo::from_tl_chat(g));
                }
                enums::Chat::Channel(ch) => {
                    chat_map.insert(-1_000_000_000_000 - ch.id, ChatInfo::from_tl_channel(ch));
                }
                _ => {}
            }
        }

        let mut out = Vec::with_capacity(dialogs.len());
        for d in dialogs {
            if let enums::Dialog::Dialog(dlg) = d {
                let key = match &dlg.peer {
                    enums::Peer::PeerUser(u) => u.user_id,
                    enums::Peer::PeerChat(c) => -c.chat_id,
                    enums::Peer::PeerChannel(ch) => -1_000_000_000_000 - ch.channel_id,
                };
                if let Some(chat) = chat_map.get(&key).cloned() {
                    out.push(DialogInfo {
                        chat,
                        top_message_id: dlg.top_message,
                        unread_count: dlg.unread_count,
                        unread_mentions_count: dlg.unread_mentions_count,
                        pinned: dlg.pinned,
                        folder_id: dlg.folder_id,
                    });
                }
            }
        }
        Ok(out)
    }

    /// Joins a public channel/supergroup (by username/ID) or a private chat via invite link (`t.me/+hash`).
    pub async fn join_chat(&self, chat_or_invite: &str) -> GramResult<bool> {
        let trimmed = chat_or_invite.trim();
        let invite_hash = trimmed
            .strip_prefix("https://t.me/+")
            .or_else(|| trimmed.strip_prefix("http://t.me/+"))
            .or_else(|| trimmed.strip_prefix("t.me/+"))
            .or_else(|| trimmed.strip_prefix("https://t.me/joinchat/"))
            .or_else(|| trimmed.strip_prefix("t.me/joinchat/"))
            .or_else(|| trimmed.strip_prefix('+'));

        if let Some(hash) = invite_hash {
            let _resp = self
                .invoke_typed(&functions::messages::ImportChatInvite {
                    hash: hash.trim_end_matches('/').to_string(),
                })
                .await?;
            return Ok(true);
        }

        let channel = self
            .resolve_input_channel(&PeerRef::from_str_or_id(trimmed))
            .await?;
        let _resp = self
            .invoke_typed(&functions::channels::JoinChannel {
                for_news: false,
                channel,
            })
            .await?;
        Ok(true)
    }

    /// Leaves a group, supergroup, or channel.
    pub async fn leave_chat(&self, chat: &PeerRef) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        match peer {
            enums::InputPeer::InputPeerChannel(ch) => {
                let _ = self
                    .invoke_typed(&functions::channels::LeaveChannel {
                        channel: enums::InputChannel::InputChannel(Box::new(types::InputChannel {
                            channel_id: ch.channel_id,
                            access_hash: ch.access_hash,
                        })),
                    })
                    .await?;
                Ok(true)
            }
            enums::InputPeer::InputPeerChat(c) => {
                let _ = self
                    .invoke_typed(&functions::messages::DeleteChatUser {
                        revoke_history: false,
                        chat_id: c.chat_id,
                        user_id: enums::InputUser::InputUserSelf,
                    })
                    .await?;
                Ok(true)
            }
            _ => Err(GramError::InvalidArgument(
                "leave_chat requires a group or channel".to_string(),
            )),
        }
    }

    /// Creates a new basic group with initial users.
    pub async fn create_group(&self, title: &str, users: Vec<PeerRef>) -> GramResult<bool> {
        let mut input_users = Vec::with_capacity(users.len());
        for u in &users {
            input_users.push(self.resolve_input_user(u).await?);
        }
        let _ = self
            .invoke_typed(&functions::messages::CreateChat {
                users: input_users,
                title: title.to_string(),
                ttl_period: None,
            })
            .await?;
        Ok(true)
    }

    /// Creates a new supergroup (optionally with forum topics enabled).
    pub async fn create_supergroup(
        &self,
        title: &str,
        description: &str,
        forum: bool,
    ) -> GramResult<bool> {
        let resp = self
            .invoke_typed(&functions::channels::CreateChannel {
                broadcast: false,
                megagroup: true,
                for_import: false,
                forum,
                title: title.to_string(),
                about: description.to_string(),
                geo_point: None,
                address: None,
                ttl_period: None,
            })
            .await?;
        self.ingest_updates_entities(&resp).await;
        Ok(true)
    }

    /// Creates a new broadcast channel.
    pub async fn create_channel(&self, title: &str, description: &str) -> GramResult<bool> {
        let resp = self
            .invoke_typed(&functions::channels::CreateChannel {
                broadcast: true,
                megagroup: false,
                for_import: false,
                forum: false,
                title: title.to_string(),
                about: description.to_string(),
                geo_point: None,
                address: None,
                ttl_period: None,
            })
            .await?;
        self.ingest_updates_entities(&resp).await;
        Ok(true)
    }

    /// Archives or unarchives chats (`folder_id = 1` for archive, `0` for main list).
    pub async fn set_chats_folder(&self, chats: Vec<PeerRef>, folder_id: i32) -> GramResult<bool> {
        let mut folder_peers = Vec::with_capacity(chats.len());
        for c in &chats {
            let peer = self.resolve_peer_ref(c).await?;
            folder_peers.push(enums::InputFolderPeer::InputFolderPeer(Box::new(
                types::InputFolderPeer { peer, folder_id },
            )));
        }
        let _ = self
            .invoke_typed(&functions::folders::EditPeerFolders { folder_peers })
            .await?;
        Ok(true)
    }

    pub async fn mark_chat_unread(&self, chat: &PeerRef, unread: bool) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        self.invoke_typed(&functions::messages::MarkDialogUnread {
            unread,
            parent_peer: None,
            peer: enums::InputDialogPeer::InputDialogPeer(Box::new(types::InputDialogPeer {
                peer,
            })),
        })
        .await
    }

    pub async fn set_chat_title(&self, chat: &PeerRef, title: &str) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        match peer {
            enums::InputPeer::InputPeerChannel(ch) => {
                let _ = self
                    .invoke_typed(&functions::channels::EditTitle {
                        channel: enums::InputChannel::InputChannel(Box::new(types::InputChannel {
                            channel_id: ch.channel_id,
                            access_hash: ch.access_hash,
                        })),
                        title: title.to_string(),
                    })
                    .await?;
                Ok(true)
            }
            enums::InputPeer::InputPeerChat(c) => {
                let _ = self
                    .invoke_typed(&functions::messages::EditChatTitle {
                        chat_id: c.chat_id,
                        title: title.to_string(),
                    })
                    .await?;
                Ok(true)
            }
            _ => Err(GramError::InvalidArgument(
                "set_chat_title requires a group or channel".to_string(),
            )),
        }
    }

    pub async fn set_chat_description(
        &self,
        chat: &PeerRef,
        description: &str,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        self.invoke_typed(&functions::messages::EditChatAbout {
            peer,
            about: description.to_string(),
        })
        .await
    }

    pub async fn set_chat_username(&self, chat: &PeerRef, username: &str) -> GramResult<bool> {
        let channel = self.resolve_input_channel(chat).await?;
        self.invoke_typed(&functions::channels::UpdateUsername {
            channel,
            username: username.trim_start_matches('@').to_string(),
        })
        .await
    }

    pub async fn set_chat_permissions(
        &self,
        chat: &PeerRef,
        permissions: &ChatPermissions,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let banned_rights =
            enums::ChatBannedRights::ChatBannedRights(Box::new(permissions.into_tl_banned_rights(0)));
        let _ = self
            .invoke_typed(&functions::messages::EditChatDefaultBannedRights {
                peer,
                banned_rights,
            })
            .await?;
        Ok(true)
    }

    pub async fn set_slow_mode(&self, chat: &PeerRef, seconds: i32) -> GramResult<bool> {
        let channel = self.resolve_input_channel(chat).await?;
        let _ = self
            .invoke_typed(&functions::channels::ToggleSlowMode { channel, seconds })
            .await?;
        Ok(true)
    }

    // ─── Moderation & Members ────────────────────────────────────────────

    pub async fn get_chat_member(
        &self,
        chat: &PeerRef,
        user: &PeerRef,
    ) -> GramResult<ChatMemberInfo> {
        let channel = self.resolve_input_channel(chat).await?;
        let participant = self.resolve_peer_ref(user).await?;
        let resp = self
            .invoke_typed(&functions::channels::GetParticipant {
                channel,
                participant,
            })
            .await?;
        let enums::channels::ChannelParticipant::ChannelParticipant(cp) = resp;
        self.cache_users_and_chats(&cp.users, &cp.chats).await;
        let umap = build_user_map(&cp.users);
        channel_participant_to_member(&cp.participant, &umap)
            .ok_or_else(|| GramError::Protocol("could not decode chat member".to_string()))
    }

    pub async fn get_chat_members(
        &self,
        chat: &PeerRef,
        filter: &str,
        query: &str,
        limit: i32,
        offset: i32,
    ) -> GramResult<Vec<ChatMemberInfo>> {
        let channel = self.resolve_input_channel(chat).await?;
        let resp = self
            .invoke_typed(&functions::channels::GetParticipants {
                channel,
                filter: parse_members_filter(filter, query),
                offset,
                limit: limit.clamp(1, 200),
                hash: 0,
            })
            .await?;
        match resp {
            enums::channels::ChannelParticipants::ChannelParticipants(cp) => {
                self.cache_users_and_chats(&cp.users, &cp.chats).await;
                let umap = build_user_map(&cp.users);
                Ok(cp
                    .participants
                    .iter()
                    .filter_map(|p| channel_participant_to_member(p, &umap))
                    .collect())
            }
            enums::channels::ChannelParticipants::ChannelParticipantsNotModified => Ok(Vec::new()),
        }
    }

    pub async fn add_chat_members(
        &self,
        chat: &PeerRef,
        users: Vec<PeerRef>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        match peer {
            enums::InputPeer::InputPeerChannel(ch) => {
                let mut input_users = Vec::with_capacity(users.len());
                for u in &users {
                    input_users.push(self.resolve_input_user(u).await?);
                }
                let _ = self
                    .invoke_typed(&functions::channels::InviteToChannel {
                        channel: enums::InputChannel::InputChannel(Box::new(types::InputChannel {
                            channel_id: ch.channel_id,
                            access_hash: ch.access_hash,
                        })),
                        users: input_users,
                    })
                    .await?;
                Ok(true)
            }
            enums::InputPeer::InputPeerChat(c) => {
                for u in &users {
                    let user_id = self.resolve_input_user(u).await?;
                    let _ = self
                        .invoke_typed(&functions::messages::AddChatUser {
                            chat_id: c.chat_id,
                            user_id,
                            fwd_limit: 50,
                        })
                        .await?;
                }
                Ok(true)
            }
            _ => Err(GramError::InvalidArgument(
                "add_chat_members requires a group or channel".to_string(),
            )),
        }
    }

    pub async fn ban_chat_member(
        &self,
        chat: &PeerRef,
        user: &PeerRef,
        until_date: i32,
    ) -> GramResult<bool> {
        let channel = self.resolve_input_channel(chat).await?;
        let participant = self.resolve_peer_ref(user).await?;
        let mut rights = ChatPermissions::none().into_tl_banned_rights(until_date);
        rights.view_messages = true;
        let _ = self
            .invoke_typed(&functions::channels::EditBanned {
                channel,
                participant,
                banned_rights: enums::ChatBannedRights::ChatBannedRights(Box::new(rights)),
            })
            .await?;
        Ok(true)
    }

    pub async fn unban_chat_member(&self, chat: &PeerRef, user: &PeerRef) -> GramResult<bool> {
        let channel = self.resolve_input_channel(chat).await?;
        let participant = self.resolve_peer_ref(user).await?;
        let rights = ChatPermissions::all().into_tl_banned_rights(0);
        let _ = self
            .invoke_typed(&functions::channels::EditBanned {
                channel,
                participant,
                banned_rights: enums::ChatBannedRights::ChatBannedRights(Box::new(rights)),
            })
            .await?;
        Ok(true)
    }

    pub async fn restrict_chat_member(
        &self,
        chat: &PeerRef,
        user: &PeerRef,
        permissions: &ChatPermissions,
        until_date: i32,
    ) -> GramResult<bool> {
        let channel = self.resolve_input_channel(chat).await?;
        let participant = self.resolve_peer_ref(user).await?;
        let rights = permissions.into_tl_banned_rights(until_date);
        let _ = self
            .invoke_typed(&functions::channels::EditBanned {
                channel,
                participant,
                banned_rights: enums::ChatBannedRights::ChatBannedRights(Box::new(rights)),
            })
            .await?;
        Ok(true)
    }

    /// Ergonomic shorthand: mutes a member (revokes all send permissions).
    pub async fn mute_member(
        &self,
        chat: &PeerRef,
        user: &PeerRef,
        until_date: i32,
    ) -> GramResult<bool> {
        self.restrict_chat_member(chat, user, &ChatPermissions::read_only(), until_date)
            .await
    }

    /// Ergonomic shorthand: kicks a member (ban + immediate unban so they can rejoin via invite).
    pub async fn kick_chat_member(&self, chat: &PeerRef, user: &PeerRef) -> GramResult<bool> {
        self.ban_chat_member(chat, user, 0).await?;
        self.unban_chat_member(chat, user).await
    }

    pub async fn promote_chat_member(
        &self,
        chat: &PeerRef,
        user: &PeerRef,
        privileges: &ChatPrivileges,
        title: &str,
    ) -> GramResult<bool> {
        let channel = self.resolve_input_channel(chat).await?;
        let user_id = self.resolve_input_user(user).await?;
        let _ = self
            .invoke_typed(&functions::channels::EditAdmin {
                channel,
                user_id,
                admin_rights: enums::ChatAdminRights::ChatAdminRights(Box::new(
                    privileges.into_tl_admin_rights(),
                )),
                rank: if title.is_empty() { None } else { Some(title.to_string()) },
            })
            .await?;
        Ok(true)
    }

    pub async fn delete_user_history(&self, chat: &PeerRef, user: &PeerRef) -> GramResult<bool> {
        let channel = self.resolve_input_channel(chat).await?;
        let participant = self.resolve_peer_ref(user).await?;
        let _ = self
            .invoke_typed(&functions::channels::DeleteParticipantHistory {
                channel,
                participant,
            })
            .await?;
        Ok(true)
    }

    // ─── Invite Links & Join Requests ────────────────────────────────────

    pub async fn export_chat_invite_link(&self, chat: &PeerRef) -> GramResult<String> {
        let info = self
            .create_chat_invite_link(chat, None, None, None, false)
            .await?;
        Ok(info.invite_link)
    }

    pub async fn create_chat_invite_link(
        &self,
        chat: &PeerRef,
        title: Option<String>,
        expire_date: Option<i32>,
        usage_limit: Option<i32>,
        creates_join_request: bool,
    ) -> GramResult<InviteLinkInfo> {
        let peer = self.resolve_peer_ref(chat).await?;
        let resp = self
            .invoke_typed(&functions::messages::ExportChatInvite {
                legacy_revoke_permanent: false,
                request_needed: creates_join_request,
                peer,
                expire_date,
                usage_limit,
                title,
                subscription_pricing: None,
            })
            .await?;
        exported_invite_to_info(&resp)
    }

    pub async fn revoke_chat_invite_link(
        &self,
        chat: &PeerRef,
        invite_link: &str,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let _ = self
            .invoke_typed(&functions::messages::EditExportedChatInvite {
                revoked: true,
                peer,
                link: invite_link.to_string(),
                expire_date: None,
                usage_limit: None,
                request_needed: None,
                title: None,
            })
            .await?;
        Ok(true)
    }

    pub async fn approve_chat_join_request(
        &self,
        chat: &PeerRef,
        user: &PeerRef,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let user_id = self.resolve_input_user(user).await?;
        let _ = self
            .invoke_typed(&functions::messages::HideChatJoinRequest {
                approved: true,
                peer,
                user_id,
            })
            .await?;
        Ok(true)
    }

    pub async fn decline_chat_join_request(
        &self,
        chat: &PeerRef,
        user: &PeerRef,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let user_id = self.resolve_input_user(user).await?;
        let _ = self
            .invoke_typed(&functions::messages::HideChatJoinRequest {
                approved: false,
                peer,
                user_id,
            })
            .await?;
        Ok(true)
    }

    pub async fn approve_all_chat_join_requests(
        &self,
        chat: &PeerRef,
        invite_link: Option<String>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let _ = self
            .invoke_typed(&functions::messages::HideAllChatJoinRequests {
                approved: true,
                peer,
                link: invite_link,
            })
            .await?;
        Ok(true)
    }

    pub async fn decline_all_chat_join_requests(
        &self,
        chat: &PeerRef,
        invite_link: Option<String>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let _ = self
            .invoke_typed(&functions::messages::HideAllChatJoinRequests {
                approved: false,
                peer,
                link: invite_link,
            })
            .await?;
        Ok(true)
    }

    // ─── Forum Topics (Layer 222 `messages.*` API) ───────────────────────

    pub async fn toggle_forum_topics(
        &self,
        chat: &PeerRef,
        enabled: bool,
        tabs: bool,
    ) -> GramResult<bool> {
        let channel = self.resolve_input_channel(chat).await?;
        let _ = self
            .invoke_typed(&functions::channels::ToggleForum {
                channel,
                enabled,
                tabs,
                sidebar: false,
            })
            .await?;
        Ok(true)
    }

    pub async fn create_forum_topic(
        &self,
        chat: &PeerRef,
        title: &str,
        icon_color: Option<i32>,
        icon_emoji_id: Option<i64>,
    ) -> GramResult<i32> {
        let peer = self.resolve_peer_ref(chat).await?;
        let resp = self
            .invoke_typed(&functions::messages::CreateForumTopic {
                title_missing: false,
                peer,
                title: title.to_string(),
                icon_color,
                icon_emoji_id,
                random_id: Self::random_id(),
                send_as: None,
            })
            .await?;
        self.ingest_updates_entities(&resp).await;
        if let enums::Updates::Updates(u) = resp {
            for upd in u.updates {
                if let enums::Update::UpdateMessageID(id) = upd {
                    return Ok(id.id);
                }
            }
        }
        Ok(0)
    }

    pub async fn edit_forum_topic(
        &self,
        chat: &PeerRef,
        topic_id: i32,
        title: Option<String>,
        icon_emoji_id: Option<i64>,
        closed: Option<bool>,
        hidden: Option<bool>,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let _ = self
            .invoke_typed(&functions::messages::EditForumTopic {
                peer,
                topic_id,
                title,
                icon_emoji_id,
                closed,
                hidden,
            })
            .await?;
        Ok(true)
    }

    pub async fn pin_forum_topic(
        &self,
        chat: &PeerRef,
        topic_id: i32,
        pinned: bool,
    ) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let _ = self
            .invoke_typed(&functions::messages::UpdatePinnedForumTopic {
                peer,
                topic_id,
                pinned,
            })
            .await?;
        Ok(true)
    }

    pub async fn delete_forum_topic(&self, chat: &PeerRef, topic_id: i32) -> GramResult<bool> {
        let peer = self.resolve_peer_ref(chat).await?;
        let _ = self
            .invoke_typed(&functions::messages::DeleteTopicHistory {
                peer,
                top_msg_id: topic_id,
            })
            .await?;
        Ok(true)
    }

    pub async fn get_forum_topics(
        &self,
        chat: &PeerRef,
        query: Option<String>,
        limit: i32,
    ) -> GramResult<Vec<ForumTopicInfo>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let resp = self
            .invoke_typed(&functions::messages::GetForumTopics {
                closed: None,
                peer,
                q: query,
                icon_emoji_id: None,
                offset_date: 0,
                offset_id: 0,
                offset_topic: 0,
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::messages::ForumTopics::ForumTopics(ft) = resp;
        self.cache_users_and_chats(&ft.users, &ft.chats).await;
        Ok(ft
            .topics
            .iter()
            .filter_map(|t| match t {
                enums::ForumTopic::ForumTopic(topic) => Some(ForumTopicInfo::from_tl(topic)),
                enums::ForumTopic::ForumTopicDeleted(_) => None,
            })
            .collect())
    }
}
