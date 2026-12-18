use gramrs_tl::{enums, functions};

use crate::client::TelegramClient;
use crate::errors::{GramError, GramResult};
use crate::types::{ChatInfo, PeerRef, UserInfo};

impl TelegramClient {
    /// Returns the authenticated account's own `UserInfo`.
    pub async fn get_me(&self) -> GramResult<UserInfo> {
        let users = self
            .invoke_typed(&functions::users::GetUsers {
                id: vec![enums::InputUser::InputUserSelf],
            })
            .await?;
        self.cache_users_and_chats(&users, &[]).await;
        for u in users {
            if let enums::User::User(user) = u {
                let info = UserInfo::from_tl(&user);
                return Ok(info);
            }
        }
        Err(GramError::Protocol(
            "users.getUsers([InputUserSelf]) returned no user".to_string(),
        ))
    }

    /// Resolves and fetches one or more users by ID or username.
    pub async fn get_users(&self, peers: Vec<PeerRef>) -> GramResult<Vec<UserInfo>> {
        if peers.is_empty() {
            return Ok(Vec::new());
        }
        let mut input_users = Vec::with_capacity(peers.len());
        for p in &peers {
            input_users.push(self.resolve_input_user(p).await?);
        }
        let users = self
            .invoke_typed(&functions::users::GetUsers { id: input_users })
            .await?;
        self.cache_users_and_chats(&users, &[]).await;
        Ok(users
            .iter()
            .filter_map(|u| match u {
                enums::User::User(user) => Some(UserInfo::from_tl(user)),
                _ => None,
            })
            .collect())
    }

    /// Returns groups/supergroups in common with `user`.
    pub async fn get_common_chats(&self, user: &PeerRef, limit: i32) -> GramResult<Vec<ChatInfo>> {
        let user_id = self.resolve_input_user(user).await?;
        let resp = self
            .invoke_typed(&functions::messages::GetCommonChats {
                user_id,
                max_id: 0,
                limit: limit.clamp(1, 100),
            })
            .await?;
        let chats = match resp {
            enums::messages::Chats::Chats(c) => c.chats,
            enums::messages::Chats::ChatsSlice(c) => c.chats,
        };
        self.cache_users_and_chats(&[], &chats).await;
        Ok(chats
            .iter()
            .filter_map(|c| match c {
                enums::Chat::Chat(g) => Some(ChatInfo::from_tl_chat(g)),
                enums::Chat::Channel(ch) => Some(ChatInfo::from_tl_channel(ch)),
                _ => None,
            })
            .collect())
    }

    /// Updates the authenticated account's first name, last name, and/or bio.
    pub async fn update_profile(
        &self,
        first_name: Option<String>,
        last_name: Option<String>,
        bio: Option<String>,
    ) -> GramResult<UserInfo> {
        let resp = self
            .invoke_typed(&functions::account::UpdateProfile {
                first_name,
                last_name,
                about: bio,
            })
            .await?;
        match resp {
            enums::User::User(u) => Ok(UserInfo::from_tl(&u)),
            _ => Err(GramError::Protocol(
                "account.updateProfile returned UserEmpty".to_string(),
            )),
        }
    }

    /// Updates the authenticated account's username.
    pub async fn set_username(&self, username: &str) -> GramResult<UserInfo> {
        let resp = self
            .invoke_typed(&functions::account::UpdateUsername {
                username: username.trim_start_matches('@').to_string(),
            })
            .await?;
        match resp {
            enums::User::User(u) => Ok(UserInfo::from_tl(&u)),
            _ => Err(GramError::Protocol(
                "account.updateUsername returned UserEmpty".to_string(),
            )),
        }
    }

    /// Blocks a user.
    pub async fn block_user(&self, user: &PeerRef) -> GramResult<bool> {
        let id = self.resolve_peer_ref(user).await?;
        self.invoke_typed(&functions::contacts::Block {
            my_stories_from: false,
            id,
        })
        .await
    }

    /// Unblocks a user.
    pub async fn unblock_user(&self, user: &PeerRef) -> GramResult<bool> {
        let id = self.resolve_peer_ref(user).await?;
        self.invoke_typed(&functions::contacts::Unblock {
            my_stories_from: false,
            id,
        })
        .await
    }

    /// Returns the account's saved contacts list.
    pub async fn get_contacts(&self) -> GramResult<Vec<UserInfo>> {
        let resp = self
            .invoke_typed(&functions::contacts::GetContacts { hash: 0 })
            .await?;
        match resp {
            enums::contacts::Contacts::Contacts(c) => {
                self.cache_users_and_chats(&c.users, &[]).await;
                Ok(c.users
                    .iter()
                    .filter_map(|u| match u {
                        enums::User::User(user) => Some(UserInfo::from_tl(user)),
                        _ => None,
                    })
                    .collect())
            }
            enums::contacts::Contacts::ContactsNotModified => Ok(Vec::new()),
        }
    }

    /// Adds a user to contacts.
    pub async fn add_contact(
        &self,
        user: &PeerRef,
        first_name: &str,
        last_name: &str,
        phone: &str,
    ) -> GramResult<bool> {
        let id = self.resolve_input_user(user).await?;
        let _ = self
            .invoke_typed(&functions::contacts::AddContact {
                add_phone_privacy_exception: false,
                id,
                first_name: first_name.to_string(),
                last_name: last_name.to_string(),
                phone: phone.to_string(),
                note: None,
            })
            .await?;
        Ok(true)
    }

    /// Deletes one or more users from contacts.
    pub async fn delete_contacts(&self, users: Vec<PeerRef>) -> GramResult<bool> {
        let mut ids = Vec::with_capacity(users.len());
        for u in &users {
            ids.push(self.resolve_input_user(u).await?);
        }
        let _ = self
            .invoke_typed(&functions::contacts::DeleteContacts { id: ids })
            .await?;
        Ok(true)
    }
}
