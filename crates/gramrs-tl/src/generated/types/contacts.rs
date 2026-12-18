#[derive(Clone, Debug, PartialEq)]
pub struct ContactsNotModified {}
impl crate::Identifiable for ContactsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xb74ba9d2;
}
impl crate::Serializable for ContactsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for ContactsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Contacts {
    pub contacts: Vec<crate::enums::Contact>,
    pub saved_count: i32,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Contacts {
    const CONSTRUCTOR_ID: u32 = 0xeae87e42;
}
impl crate::Serializable for Contacts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.contacts.serialize(buf);
        self.saved_count.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Contacts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let contacts = <Vec<crate::enums::Contact>>::deserialize(buf)?;
        let saved_count = <i32>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            contacts,
            saved_count,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportedContacts {
    pub imported: Vec<crate::enums::ImportedContact>,
    pub popular_invites: Vec<crate::enums::PopularContact>,
    pub retry_contacts: Vec<i64>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ImportedContacts {
    const CONSTRUCTOR_ID: u32 = 0x77d01c3b;
}
impl crate::Serializable for ImportedContacts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.imported.serialize(buf);
        self.popular_invites.serialize(buf);
        self.retry_contacts.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ImportedContacts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let imported = <Vec<crate::enums::ImportedContact>>::deserialize(buf)?;
        let popular_invites = <Vec<crate::enums::PopularContact>>::deserialize(buf)?;
        let retry_contacts = <Vec<i64>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            imported,
            popular_invites,
            retry_contacts,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Blocked {
    pub blocked: Vec<crate::enums::PeerBlocked>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Blocked {
    const CONSTRUCTOR_ID: u32 = 0x0ade1591;
}
impl crate::Serializable for Blocked {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.blocked.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Blocked {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let blocked = <Vec<crate::enums::PeerBlocked>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            blocked,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlockedSlice {
    pub count: i32,
    pub blocked: Vec<crate::enums::PeerBlocked>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for BlockedSlice {
    const CONSTRUCTOR_ID: u32 = 0xe1664194;
}
impl crate::Serializable for BlockedSlice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.blocked.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for BlockedSlice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let blocked = <Vec<crate::enums::PeerBlocked>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            blocked,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub my_results: Vec<crate::enums::Peer>,
    pub results: Vec<crate::enums::Peer>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Found {
    const CONSTRUCTOR_ID: u32 = 0xb3134d9d;
}
impl crate::Serializable for Found {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.my_results.serialize(buf);
        self.results.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Found {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let my_results = <Vec<crate::enums::Peer>>::deserialize(buf)?;
        let results = <Vec<crate::enums::Peer>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            my_results,
            results,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedPeer {
    pub peer: crate::enums::Peer,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ResolvedPeer {
    const CONSTRUCTOR_ID: u32 = 0x7f077ad9;
}
impl crate::Serializable for ResolvedPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ResolvedPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let peer = <crate::enums::Peer>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            peer,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TopPeersNotModified {}
impl crate::Identifiable for TopPeersNotModified {
    const CONSTRUCTOR_ID: u32 = 0xde266ef5;
}
impl crate::Serializable for TopPeersNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for TopPeersNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TopPeers {
    pub categories: Vec<crate::enums::TopPeerCategoryPeers>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for TopPeers {
    const CONSTRUCTOR_ID: u32 = 0x70b772a8;
}
impl crate::Serializable for TopPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.categories.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for TopPeers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let categories = <Vec<crate::enums::TopPeerCategoryPeers>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            categories,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TopPeersDisabled {}
impl crate::Identifiable for TopPeersDisabled {
    const CONSTRUCTOR_ID: u32 = 0xb52c939d;
}
impl crate::Serializable for TopPeersDisabled {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for TopPeersDisabled {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ContactBirthdays {
    pub contacts: Vec<crate::enums::ContactBirthday>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ContactBirthdays {
    const CONSTRUCTOR_ID: u32 = 0x114ff30d;
}
impl crate::Serializable for ContactBirthdays {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.contacts.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ContactBirthdays {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let contacts = <Vec<crate::enums::ContactBirthday>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            contacts,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SponsoredPeersEmpty {}
impl crate::Identifiable for SponsoredPeersEmpty {
    const CONSTRUCTOR_ID: u32 = 0xea32b4b1;
}
impl crate::Serializable for SponsoredPeersEmpty {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for SponsoredPeersEmpty {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SponsoredPeers {
    pub peers: Vec<crate::enums::SponsoredPeer>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for SponsoredPeers {
    const CONSTRUCTOR_ID: u32 = 0xeb032884;
}
impl crate::Serializable for SponsoredPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peers.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for SponsoredPeers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let peers = <Vec<crate::enums::SponsoredPeer>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            peers,
            chats,
            users,
        })
    }
}

