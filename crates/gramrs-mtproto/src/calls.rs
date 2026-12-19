use gramrs_tl::{enums, functions, types};

use crate::client::TelegramClient;
use crate::errors::{GramError, GramResult};
use crate::types::PeerRef;

/// Lightweight reference to an active Telegram Group Call (`InputGroupCall`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupCallRef {
    pub id: i64,
    pub access_hash: i64,
}

impl GroupCallRef {
    pub fn to_tl(&self) -> enums::InputGroupCall {
        enums::InputGroupCall::InputGroupCall(Box::new(types::InputGroupCall {
            id: self.id,
            access_hash: self.access_hash,
        }))
    }
}

impl TelegramClient {
    /// Resolves the active group voice chat (`InputGroupCall`) for a group, supergroup, or channel.
    ///
    /// Also returns the canonical numeric `chat_id` for tracking active calls.
    pub async fn get_group_call_for_peer(&self, chat: &PeerRef) -> GramResult<(i64, GroupCallRef)> {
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
                let call_opt = match &cf.full_chat {
                    enums::ChatFull::ChannelFull(full) => full.call.as_ref(),
                    enums::ChatFull::ChatFull(full) => full.call.as_ref(),
                    _ => None,
                };
                let igc = call_opt.ok_or_else(|| {
                    GramError::Protocol(
                        "No active group voice chat in this channel/supergroup. Start a voice chat first."
                            .to_string(),
                    )
                })?;
                let call_ref = extract_input_group_call(igc)?;
                let canonical_id = -1_000_000_000_000i64 - ch.channel_id;
                Ok((canonical_id, call_ref))
            }
            enums::InputPeer::InputPeerChat(c) => {
                let resp = self
                    .invoke_typed(&functions::messages::GetFullChat { chat_id: c.chat_id })
                    .await?;
                let enums::messages::ChatFull::ChatFull(cf) = resp;
                self.cache_users_and_chats(&cf.users, &cf.chats).await;
                let call_opt = match &cf.full_chat {
                    enums::ChatFull::ChatFull(full) => full.call.as_ref(),
                    enums::ChatFull::ChannelFull(full) => full.call.as_ref(),
                    _ => None,
                };
                let igc = call_opt.ok_or_else(|| {
                    GramError::Protocol(
                        "No active group voice chat in this group. Start a voice chat first."
                            .to_string(),
                    )
                })?;
                let call_ref = extract_input_group_call(igc)?;
                let canonical_id = -c.chat_id;
                Ok((canonical_id, call_ref))
            }
            _ => Err(GramError::PeerIdInvalid(
                "Group voice chats are only supported in groups, supergroups, and channels."
                    .to_string(),
            )),
        }
    }

    /// Creates a new group voice chat in `chat` via `phone.createGroupCall`.
    pub async fn create_group_call(
        &self,
        chat: &PeerRef,
        title: Option<String>,
    ) -> GramResult<(i64, GroupCallRef)> {
        let peer = self.resolve_peer_ref(chat).await?;
        let canonical_id = match &peer {
            enums::InputPeer::InputPeerChannel(ch) => -1_000_000_000_000i64 - ch.channel_id,
            enums::InputPeer::InputPeerChat(c) => -c.chat_id,
            _ => {
                return Err(GramError::PeerIdInvalid(
                    "Group voice chats can only be created in groups, supergroups, or channels."
                        .to_string(),
                ));
            }
        };

        let random_id: i32 = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(1)
            & 0x7FFF_FFFF) as i32;

        let updates = self
            .invoke_typed(&functions::phone::CreateGroupCall {
                rtmp_stream: false,
                peer,
                random_id: if random_id == 0 { 1 } else { random_id },
                title,
                schedule_date: None,
            })
            .await?;

        if let Some(call_ref) = extract_created_group_call(&updates) {
            return Ok((canonical_id, call_ref));
        }

        // Fallback: fetch full chat/channel to retrieve the newly created InputGroupCall.
        self.get_group_call_for_peer(chat).await
    }

    /// Resolves the active group voice chat, or creates one automatically when `auto_create` is true.
    pub async fn get_or_create_group_call(
        &self,
        chat: &PeerRef,
        auto_create: bool,
        title: Option<String>,
    ) -> GramResult<(i64, GroupCallRef)> {
        match self.get_group_call_for_peer(chat).await {
            Ok(res) => Ok(res),
            Err(_) if auto_create => self.create_group_call(chat, title).await,
            Err(e) => Err(e),
        }
    }

    /// Invokes `phone.joinGroupCall` with the local WebRTC join JSON payload and returns
    /// Telegram's `UpdateGroupCallConnection` transport/audio JSON string.
    pub async fn join_group_call_signaling(
        &self,
        call: GroupCallRef,
        params_json: String,
        muted: bool,
        invite_hash: Option<String>,
        join_as: Option<&PeerRef>,
    ) -> GramResult<String> {
        let join_as_peer = match join_as {
            Some(p) => self.resolve_peer_ref(p).await?,
            None => enums::InputPeer::InputPeerSelf,
        };

        let updates = self
            .invoke_typed(&functions::phone::JoinGroupCall {
                muted,
                video_stopped: true,
                call: call.to_tl(),
                join_as: join_as_peer,
                invite_hash,
                public_key: None,
                block: None,
                params: enums::DataJSON::DataJSON(Box::new(types::DataJSON {
                    data: params_json,
                })),
            })
            .await?;

        extract_group_call_connection_json(&updates).ok_or_else(|| {
            GramError::Protocol(
                "Telegram did not return UpdateGroupCallConnection in phone.joinGroupCall response"
                    .to_string(),
            )
        })
    }

    /// Invokes `phone.leaveGroupCall` to cleanly disconnect from the group call.
    pub async fn leave_group_call_signaling(
        &self,
        call: GroupCallRef,
        source: i32,
    ) -> GramResult<()> {
        let _ = self
            .invoke_typed(&functions::phone::LeaveGroupCall {
                call: call.to_tl(),
                source,
            })
            .await?;
        Ok(())
    }

    /// Updates our own mute state in the group call via `phone.editGroupCallParticipant`.
    pub async fn set_group_call_muted(
        &self,
        call: GroupCallRef,
        muted: bool,
    ) -> GramResult<()> {
        let _ = self
            .invoke_typed(&functions::phone::EditGroupCallParticipant {
                call: call.to_tl(),
                participant: enums::InputPeer::InputPeerSelf,
                muted: Some(muted),
                volume: None,
                raise_hand: None,
                video_stopped: None,
                video_paused: None,
                presentation_paused: None,
            })
            .await?;
        Ok(())
    }
}

fn extract_input_group_call(igc: &enums::InputGroupCall) -> GramResult<GroupCallRef> {
    match igc {
        enums::InputGroupCall::InputGroupCall(c) => Ok(GroupCallRef {
            id: c.id,
            access_hash: c.access_hash,
        }),
        _ => Err(GramError::Protocol(
            "Unsupported InputGroupCall variant (expected standard group call)".to_string(),
        )),
    }
}

fn extract_group_call_connection_json(updates: &enums::Updates) -> Option<String> {
    let list = match updates {
        enums::Updates::Updates(u) => &u.updates,
        enums::Updates::UpdatesCombined(u) => &u.updates,
        _ => return None,
    };
    for upd in list {
        if let enums::Update::UpdateGroupCallConnection(conn) = upd {
            if !conn.presentation {
                let enums::DataJSON::DataJSON(ref dj) = conn.params;
                return Some(dj.data.clone());
            }
        }
    }
    None
}

fn extract_created_group_call(updates: &enums::Updates) -> Option<GroupCallRef> {
    let list = match updates {
        enums::Updates::Updates(u) => &u.updates,
        enums::Updates::UpdatesCombined(u) => &u.updates,
        _ => return None,
    };
    for upd in list {
        if let enums::Update::UpdateGroupCall(gc) = upd {
            if let enums::GroupCall::GroupCall(call) = &gc.call {
                return Some(GroupCallRef {
                    id: call.id,
                    access_hash: call.access_hash,
                });
            }
        }
    }
    None
}
