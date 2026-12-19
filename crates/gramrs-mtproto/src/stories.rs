use crate::errors::GramError;
use std::path::Path;

use gramrs_tl::{enums, functions, types};
use rand::RngExt;

use crate::client::TelegramClient;
use crate::errors::GramResult;
use crate::file_id::decode_file_id;
use crate::formatting::parse_text;
use crate::media;
use crate::types::{PeerRef, ReactionInput, StoryAlbumInfo, StoryInfo};

fn peer_id_from_tl(peer: &enums::Peer) -> i64 {
    match peer {
        enums::Peer::PeerUser(u) => u.user_id,
        enums::Peer::PeerChat(c) => -c.chat_id,
        enums::Peer::PeerChannel(ch) => -1_000_000_000_000 - ch.channel_id,
    }
}

fn story_from_tl(item: &enums::StoryItem, chat_id: i64) -> Option<StoryInfo> {
    match item {
        enums::StoryItem::StoryItem(s) => {
            let (views_count, forwards_count, reactions_count) = match &s.views {
                Some(enums::StoryViews::StoryViews(v)) => {
                    (Some(v.views_count), v.forwards_count, v.reactions_count)
                }
                None => (None, None, None),
            };
            let mut media = media::extract_media_info(&s.media);
            if let Some(ref mut m) = media {
                m.origin_chat_id = Some(chat_id);
                m.origin_message_id = Some(s.id);
            }
            Some(StoryInfo {
                id: s.id,
                chat_id,
                from_id: s.from_id.as_ref().map(peer_id_from_tl),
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
                views_count,
                forwards_count,
                reactions_count,
                media,
                albums: s.albums.clone().unwrap_or_default(),
            })
        }
        enums::StoryItem::StoryItemSkipped(s) => Some(StoryInfo {
            id: s.id,
            chat_id,
            date: s.date,
            expire_date: s.expire_date,
            close_friends: s.close_friends,
            ..Default::default()
        }),
        enums::StoryItem::StoryItemDeleted(_) => None,
    }
}

fn build_privacy_rules(privacy: &str) -> Vec<enums::InputPrivacyRule> {
    match privacy.trim().to_ascii_lowercase().as_str() {
        "contacts" => vec![enums::InputPrivacyRule::InputPrivacyValueAllowContacts],
        "close_friends" | "closefriends" => {
            vec![enums::InputPrivacyRule::InputPrivacyValueAllowCloseFriends]
        }
        "nobody" | "none" | "private" => vec![enums::InputPrivacyRule::InputPrivacyValueDisallowAll],
        _ => vec![enums::InputPrivacyRule::InputPrivacyValueAllowAll],
    }
}

impl TelegramClient {
    /// Checks how many stories can still be posted to `peer` (e.g. `"me"` or a channel).
    pub async fn can_post_stories(&self, peer: &PeerRef) -> GramResult<i32> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::stories::CanSendStory { peer: input_peer })
            .await?;
        let enums::stories::CanSendStoryCount::CanSendStoryCount(c) = res;
        Ok(c.count_remains)
    }

    /// Sends a new photo or video story (supporting Layer 222 story albums, privacy, and period).
    #[allow(clippy::too_many_arguments)]
    pub async fn send_story(
        &self,
        peer: &PeerRef,
        media_source: &str,
        caption: Option<String>,
        parse_mode: Option<String>,
        privacy: &str,
        period: Option<i32>,
        pinned: bool,
        protect_content: bool,
        albums: Option<Vec<i32>>,
    ) -> GramResult<i32> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let tl_media = if Path::new(media_source).exists() {
            let path = Path::new(media_source);
            let uploaded = self.upload_via_pool(path, None, None, None).await?;
            let mime = media::guess_mime_type(&uploaded.file_name);
            if mime.starts_with("video/") {
                enums::InputMedia::InputMediaUploadedDocument(Box::new(
                    types::InputMediaUploadedDocument {
                        nosound_video: false,
                        force_file: false,
                        spoiler: false,
                        file: uploaded.input_file,
                        thumb: None,
                        mime_type: mime.to_string(),
                        attributes: vec![enums::DocumentAttribute::DocumentAttributeVideo(
                            Box::new(types::DocumentAttributeVideo {
                                round_message: false,
                                supports_streaming: true,
                                nosound: false,
                                duration: 0.0,
                                w: 0,
                                h: 0,
                                preload_prefix_size: None,
                                video_start_ts: None,
                                video_codec: None,
                            }),
                        )],
                        stickers: None,
                        video_cover: None,
                        video_timestamp: None,
                        ttl_seconds: None,
                    },
                ))
            } else {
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
            }
        } else {
            decode_file_id(media_source)?.to_input_media(false)
        };

        let eff_pm = self.effective_parse_mode(parse_mode.as_deref());
        let (cap_text, cap_ents) = match caption {
            Some(c) => {
                let (plain, ents) = parse_text(&c, eff_pm.as_deref()).map_err(GramError::InvalidArgument)?;
                (Some(plain), ents)
            }
            None => (None, None),
        };

        let random_id: i64 = rand::rng().random();
        let updates = self
            .invoke_typed(&functions::stories::SendStory {
                pinned,
                noforwards: protect_content,
                fwd_modified: false,
                peer: input_peer,
                media: tl_media,
                media_areas: None,
                caption: cap_text,
                entities: cap_ents,
                privacy_rules: build_privacy_rules(privacy),
                random_id,
                period,
                fwd_from_id: None,
                fwd_from_story: None,
                albums,
                music: None,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;

        if let enums::Updates::Updates(u) = updates {
            for upd in u.updates {
                if let enums::Update::UpdateStory(us) = upd {
                    if let enums::StoryItem::StoryItem(si) = us.story {
                        return Ok(si.id);
                    }
                }
            }
        }
        Ok(0)
    }

    /// Edits the caption of an existing story.
    pub async fn edit_story_caption(
        &self,
        peer: &PeerRef,
        story_id: i32,
        caption: &str,
        parse_mode: Option<String>,
    ) -> GramResult<bool> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let eff_pm = self.effective_parse_mode(parse_mode.as_deref());
        let (plain, ents) = parse_text(caption, eff_pm.as_deref()).map_err(GramError::InvalidArgument)?;
        let updates = self
            .invoke_typed(&functions::stories::EditStory {
                peer: input_peer,
                id: story_id,
                media: None,
                media_areas: None,
                caption: Some(plain),
                entities: ents,
                privacy_rules: None,
                music: None,
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Deletes one or more stories from `peer`.
    pub async fn delete_stories(&self, peer: &PeerRef, story_ids: Vec<i32>) -> GramResult<Vec<i32>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        self.invoke_typed(&functions::stories::DeleteStories {
            peer: input_peer,
            id: story_ids,
        })
        .await
    }

    /// Pins or unpins stories on `peer`'s profile.
    pub async fn pin_chat_stories(
        &self,
        peer: &PeerRef,
        story_ids: Vec<i32>,
        pinned: bool,
    ) -> GramResult<Vec<i32>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        self.invoke_typed(&functions::stories::TogglePinned {
            peer: input_peer,
            id: story_ids,
            pinned,
        })
        .await
    }

    /// Fetches all active stories visible in the current account's story feed.
    pub async fn get_all_stories(&self, hidden: bool) -> GramResult<Vec<StoryInfo>> {
        let res = self
            .invoke_typed(&functions::stories::GetAllStories {
                next: false,
                hidden,
                state: None,
            })
            .await?;
        match res {
            enums::stories::AllStories::AllStories(all) => {
                self.cache_users_and_chats(&all.users, &all.chats).await;
                let mut out = Vec::new();
                for ps in &all.peer_stories {
                    let enums::PeerStories::PeerStories(p) = ps;
                    let cid = peer_id_from_tl(&p.peer);
                    for st in &p.stories {
                        if let Some(info) = story_from_tl(st, cid) {
                            out.push(info);
                        }
                    }
                }
                Ok(out)
            }
            enums::stories::AllStories::AllStoriesNotModified(_) => Ok(Vec::new()),
        }
    }

    /// Fetches all active stories posted by a specific user or channel.
    pub async fn get_chat_stories(&self, peer: &PeerRef) -> GramResult<Vec<StoryInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::stories::GetPeerStories { peer: input_peer })
            .await?;
        let enums::stories::PeerStories::PeerStories(ps) = res;
        self.cache_users_and_chats(&ps.users, &ps.chats).await;
        let enums::PeerStories::PeerStories(inner) = ps.stories;
        let cid = peer_id_from_tl(&inner.peer);
        Ok(inner
            .stories
            .iter()
            .filter_map(|s| story_from_tl(s, cid))
            .collect())
    }

    /// Fetches pinned stories for `peer`.
    pub async fn get_pinned_stories(
        &self,
        peer: &PeerRef,
        offset_id: i32,
        limit: i32,
    ) -> GramResult<Vec<StoryInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::stories::GetPinnedStories {
                peer: input_peer,
                offset_id,
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::stories::Stories::Stories(st) = res;
        self.cache_users_and_chats(&st.users, &st.chats).await;
        Ok(st
            .stories
            .iter()
            .filter_map(|s| story_from_tl(s, 0))
            .collect())
    }

    /// Fetches archived stories for `peer`.
    pub async fn get_archived_stories(
        &self,
        peer: &PeerRef,
        offset_id: i32,
        limit: i32,
    ) -> GramResult<Vec<StoryInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::stories::GetStoriesArchive {
                peer: input_peer,
                offset_id,
                limit: limit.clamp(1, 100),
            })
            .await?;
        let enums::stories::Stories::Stories(st) = res;
        self.cache_users_and_chats(&st.users, &st.chats).await;
        Ok(st
            .stories
            .iter()
            .filter_map(|s| story_from_tl(s, 0))
            .collect())
    }

    /// Fetches specific stories by ID.
    pub async fn get_stories(&self, peer: &PeerRef, story_ids: Vec<i32>) -> GramResult<Vec<StoryInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::stories::GetStoriesByID {
                peer: input_peer,
                id: story_ids,
            })
            .await?;
        let enums::stories::Stories::Stories(st) = res;
        self.cache_users_and_chats(&st.users, &st.chats).await;
        Ok(st
            .stories
            .iter()
            .filter_map(|s| story_from_tl(s, 0))
            .collect())
    }

    /// Marks stories up to `max_id` as read.
    pub async fn read_chat_stories(&self, peer: &PeerRef, max_id: i32) -> GramResult<Vec<i32>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        self.invoke_typed(&functions::stories::ReadStories {
            peer: input_peer,
            max_id,
        })
        .await
    }

    /// Increments view counters on one or more stories.
    pub async fn view_stories(&self, peer: &PeerRef, story_ids: Vec<i32>) -> GramResult<bool> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        self.invoke_typed(&functions::stories::IncrementStoryViews {
            peer: input_peer,
            id: story_ids,
        })
        .await
    }

    /// Exports a shareable link to a story.
    pub async fn export_story_link(&self, peer: &PeerRef, story_id: i32) -> GramResult<String> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::stories::ExportStoryLink {
                peer: input_peer,
                id: story_id,
            })
            .await?;
        let enums::ExportedStoryLink::ExportedStoryLink(l) = res;
        Ok(l.link)
    }

    /// Activates Telegram Premium Stories Stealth Mode (hiding past and/or future views).
    pub async fn enable_stealth_mode(&self, past: bool, future: bool) -> GramResult<bool> {
        let updates = self
            .invoke_typed(&functions::stories::ActivateStealthMode { past, future })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Sends a reaction to a story.
    pub async fn send_story_reaction(
        &self,
        peer: &PeerRef,
        story_id: i32,
        reaction: ReactionInput,
        add_to_recent: bool,
    ) -> GramResult<bool> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let updates = self
            .invoke_typed(&functions::stories::SendReaction {
                add_to_recent,
                peer: input_peer,
                story_id,
                reaction: reaction.into_tl(),
            })
            .await?;
        self.ingest_updates_entities(&updates).await;
        Ok(true)
    }

    /// Hides or unhides a peer's stories from the main story bar.
    pub async fn toggle_peer_stories_hidden(
        &self,
        peer: &PeerRef,
        hidden: bool,
    ) -> GramResult<bool> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        self.invoke_typed(&functions::stories::TogglePeerStoriesHidden {
            peer: input_peer,
            hidden,
        })
        .await
    }

    /// Creates a Layer 222 Story Album on `peer`.
    pub async fn create_story_album(
        &self,
        peer: &PeerRef,
        title: &str,
        story_ids: Vec<i32>,
    ) -> GramResult<StoryAlbumInfo> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::stories::CreateAlbum {
                peer: input_peer,
                title: title.to_string(),
                stories: story_ids,
            })
            .await?;
        let enums::StoryAlbum::StoryAlbum(a) = res;
        Ok(StoryAlbumInfo {
            album_id: a.album_id,
            title: a.title,
        })
    }

    /// Deletes a Layer 222 Story Album from `peer`.
    pub async fn delete_story_album(&self, peer: &PeerRef, album_id: i32) -> GramResult<bool> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        self.invoke_typed(&functions::stories::DeleteAlbum {
            peer: input_peer,
            album_id,
        })
        .await
    }

    /// Lists all Layer 222 Story Albums on `peer`.
    pub async fn get_story_albums(&self, peer: &PeerRef) -> GramResult<Vec<StoryAlbumInfo>> {
        let input_peer = self.resolve_peer_ref(peer).await?;
        let res = self
            .invoke_typed(&functions::stories::GetAlbums {
                peer: input_peer,
                hash: 0,
            })
            .await?;
        match res {
            enums::stories::Albums::Albums(a) => Ok(a
                .albums
                .into_iter()
                .map(|item| {
                    let enums::StoryAlbum::StoryAlbum(al) = item;
                    StoryAlbumInfo {
                        album_id: al.album_id,
                        title: al.title,
                    }
                })
                .collect()),
            enums::stories::Albums::AlbumsNotModified => Ok(Vec::new()),
        }
    }
}
