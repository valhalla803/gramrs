#[derive(Clone, Debug, PartialEq)]
pub struct GetContactIDs {
    pub hash: i64,
}
impl crate::Identifiable for GetContactIDs {
    const CONSTRUCTOR_ID: u32 = 0x7adc669d;
}
impl crate::Serializable for GetContactIDs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetContactIDs {
    type Return = Vec<i32>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStatuses {}
impl crate::Identifiable for GetStatuses {
    const CONSTRUCTOR_ID: u32 = 0xc4a353ee;
}
impl crate::Serializable for GetStatuses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetStatuses {
    type Return = Vec<crate::enums::ContactStatus>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetContacts {
    pub hash: i64,
}
impl crate::Identifiable for GetContacts {
    const CONSTRUCTOR_ID: u32 = 0x5dd69e12;
}
impl crate::Serializable for GetContacts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetContacts {
    type Return = crate::enums::contacts::Contacts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportContacts {
    pub contacts: Vec<crate::enums::InputContact>,
}
impl crate::Identifiable for ImportContacts {
    const CONSTRUCTOR_ID: u32 = 0x2c800be5;
}
impl crate::Serializable for ImportContacts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.contacts.serialize(buf);
    }
}
impl crate::RemoteCall for ImportContacts {
    type Return = crate::enums::contacts::ImportedContacts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteContacts {
    pub id: Vec<crate::enums::InputUser>,
}
impl crate::Identifiable for DeleteContacts {
    const CONSTRUCTOR_ID: u32 = 0x096a0e00;
}
impl crate::Serializable for DeleteContacts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteContacts {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteByPhones {
    pub phones: Vec<String>,
}
impl crate::Identifiable for DeleteByPhones {
    const CONSTRUCTOR_ID: u32 = 0x1013fd9e;
}
impl crate::Serializable for DeleteByPhones {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phones.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteByPhones {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub my_stories_from: bool,
    pub id: crate::enums::InputPeer,
}
impl crate::Identifiable for Block {
    const CONSTRUCTOR_ID: u32 = 0x2e2e8734;
}
impl crate::Serializable for Block {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.my_stories_from { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for Block {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Unblock {
    pub my_stories_from: bool,
    pub id: crate::enums::InputPeer,
}
impl crate::Identifiable for Unblock {
    const CONSTRUCTOR_ID: u32 = 0xb550d328;
}
impl crate::Serializable for Unblock {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.my_stories_from { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for Unblock {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBlocked {
    pub my_stories_from: bool,
    pub offset: i32,
    pub limit: i32,
}
impl crate::Identifiable for GetBlocked {
    const CONSTRUCTOR_ID: u32 = 0x9a868f80;
}
impl crate::Serializable for GetBlocked {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.my_stories_from { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetBlocked {
    type Return = crate::enums::contacts::Blocked;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub broadcasts: bool,
    pub bots: bool,
    pub q: String,
    pub limit: i32,
}
impl crate::Identifiable for Search {
    const CONSTRUCTOR_ID: u32 = 0x05f58d0f;
}
impl crate::Serializable for Search {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.broadcasts { _flag_flags |= 1 << 0; }
        if self.bots { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.q.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for Search {
    type Return = crate::enums::contacts::Found;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolveUsername {
    pub username: String,
    pub referer: Option<String>,
}
impl crate::Identifiable for ResolveUsername {
    const CONSTRUCTOR_ID: u32 = 0x725afbbc;
}
impl crate::Serializable for ResolveUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.referer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.username.serialize(buf);
        if let Some(ref v) = self.referer { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ResolveUsername {
    type Return = crate::enums::contacts::ResolvedPeer;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTopPeers {
    pub correspondents: bool,
    pub bots_pm: bool,
    pub bots_inline: bool,
    pub phone_calls: bool,
    pub forward_users: bool,
    pub forward_chats: bool,
    pub groups: bool,
    pub channels: bool,
    pub bots_app: bool,
    pub bots_guestchat: bool,
    pub offset: i32,
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetTopPeers {
    const CONSTRUCTOR_ID: u32 = 0x973478b6;
}
impl crate::Serializable for GetTopPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.correspondents { _flag_flags |= 1 << 0; }
        if self.bots_pm { _flag_flags |= 1 << 1; }
        if self.bots_inline { _flag_flags |= 1 << 2; }
        if self.phone_calls { _flag_flags |= 1 << 3; }
        if self.forward_users { _flag_flags |= 1 << 4; }
        if self.forward_chats { _flag_flags |= 1 << 5; }
        if self.groups { _flag_flags |= 1 << 10; }
        if self.channels { _flag_flags |= 1 << 15; }
        if self.bots_app { _flag_flags |= 1 << 16; }
        if self.bots_guestchat { _flag_flags |= 1 << 17; }
        (_flag_flags as i32).serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetTopPeers {
    type Return = crate::enums::contacts::TopPeers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetTopPeerRating {
    pub category: crate::enums::TopPeerCategory,
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for ResetTopPeerRating {
    const CONSTRUCTOR_ID: u32 = 0x1ae373ac;
}
impl crate::Serializable for ResetTopPeerRating {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.category.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for ResetTopPeerRating {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetSaved {}
impl crate::Identifiable for ResetSaved {
    const CONSTRUCTOR_ID: u32 = 0x879537f1;
}
impl crate::Serializable for ResetSaved {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ResetSaved {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSaved {}
impl crate::Identifiable for GetSaved {
    const CONSTRUCTOR_ID: u32 = 0x82f1e39f;
}
impl crate::Serializable for GetSaved {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetSaved {
    type Return = Vec<crate::enums::SavedContact>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleTopPeers {
    pub enabled: bool,
}
impl crate::Identifiable for ToggleTopPeers {
    const CONSTRUCTOR_ID: u32 = 0x8514bdda;
}
impl crate::Serializable for ToggleTopPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleTopPeers {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AddContact {
    pub add_phone_privacy_exception: bool,
    pub id: crate::enums::InputUser,
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub note: Option<crate::enums::TextWithEntities>,
}
impl crate::Identifiable for AddContact {
    const CONSTRUCTOR_ID: u32 = 0xd9ba2e54;
}
impl crate::Serializable for AddContact {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.add_phone_privacy_exception { _flag_flags |= 1 << 0; }
        if self.note.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        self.first_name.serialize(buf);
        self.last_name.serialize(buf);
        self.phone.serialize(buf);
        if let Some(ref v) = self.note { v.serialize(buf); }
    }
}
impl crate::RemoteCall for AddContact {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcceptContact {
    pub id: crate::enums::InputUser,
}
impl crate::Identifiable for AcceptContact {
    const CONSTRUCTOR_ID: u32 = 0xf831a20f;
}
impl crate::Serializable for AcceptContact {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for AcceptContact {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetLocated {
    pub background: bool,
    pub geo_point: crate::enums::InputGeoPoint,
    pub self_expires: Option<i32>,
}
impl crate::Identifiable for GetLocated {
    const CONSTRUCTOR_ID: u32 = 0xd348bc44;
}
impl crate::Serializable for GetLocated {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.background { _flag_flags |= 1 << 1; }
        if self.self_expires.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.geo_point.serialize(buf);
        if let Some(ref v) = self.self_expires { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetLocated {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlockFromReplies {
    pub delete_message: bool,
    pub delete_history: bool,
    pub report_spam: bool,
    pub msg_id: i32,
}
impl crate::Identifiable for BlockFromReplies {
    const CONSTRUCTOR_ID: u32 = 0x29a8962c;
}
impl crate::Serializable for BlockFromReplies {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.delete_message { _flag_flags |= 1 << 0; }
        if self.delete_history { _flag_flags |= 1 << 1; }
        if self.report_spam { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for BlockFromReplies {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvePhone {
    pub phone: String,
}
impl crate::Identifiable for ResolvePhone {
    const CONSTRUCTOR_ID: u32 = 0x8af94344;
}
impl crate::Serializable for ResolvePhone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone.serialize(buf);
    }
}
impl crate::RemoteCall for ResolvePhone {
    type Return = crate::enums::contacts::ResolvedPeer;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportContactToken {}
impl crate::Identifiable for ExportContactToken {
    const CONSTRUCTOR_ID: u32 = 0xf8654027;
}
impl crate::Serializable for ExportContactToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ExportContactToken {
    type Return = crate::enums::ExportedContactToken;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportContactToken {
    pub token: String,
}
impl crate::Identifiable for ImportContactToken {
    const CONSTRUCTOR_ID: u32 = 0x13005788;
}
impl crate::Serializable for ImportContactToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.token.serialize(buf);
    }
}
impl crate::RemoteCall for ImportContactToken {
    type Return = crate::enums::User;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditCloseFriends {
    pub id: Vec<i64>,
}
impl crate::Identifiable for EditCloseFriends {
    const CONSTRUCTOR_ID: u32 = 0xba6705f0;
}
impl crate::Serializable for EditCloseFriends {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for EditCloseFriends {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBlocked {
    pub my_stories_from: bool,
    pub id: Vec<crate::enums::InputPeer>,
    pub limit: i32,
}
impl crate::Identifiable for SetBlocked {
    const CONSTRUCTOR_ID: u32 = 0x94c65c76;
}
impl crate::Serializable for SetBlocked {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.my_stories_from { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for SetBlocked {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBirthdays {}
impl crate::Identifiable for GetBirthdays {
    const CONSTRUCTOR_ID: u32 = 0xdaeda864;
}
impl crate::Serializable for GetBirthdays {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetBirthdays {
    type Return = crate::enums::contacts::ContactBirthdays;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSponsoredPeers {
    pub q: String,
}
impl crate::Identifiable for GetSponsoredPeers {
    const CONSTRUCTOR_ID: u32 = 0xb6c8c393;
}
impl crate::Serializable for GetSponsoredPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.q.serialize(buf);
    }
}
impl crate::RemoteCall for GetSponsoredPeers {
    type Return = crate::enums::contacts::SponsoredPeers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateContactNote {
    pub id: crate::enums::InputUser,
    pub note: crate::enums::TextWithEntities,
}
impl crate::Identifiable for UpdateContactNote {
    const CONSTRUCTOR_ID: u32 = 0x139f63fb;
}
impl crate::Serializable for UpdateContactNote {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.note.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateContactNote {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportNoPaidMessagesToken {
    pub revoke: bool,
    pub temporary: bool,
}
impl crate::Identifiable for ExportNoPaidMessagesToken {
    const CONSTRUCTOR_ID: u32 = 0x83c586ae;
}
impl crate::Serializable for ExportNoPaidMessagesToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.revoke { _flag_flags |= 1 << 0; }
        if self.temporary { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for ExportNoPaidMessagesToken {
    type Return = crate::enums::ExportedNoPaidMessagesToken;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportNoPaidMessagesToken {
    pub user_id: crate::enums::InputUser,
    pub token: String,
}
impl crate::Identifiable for ImportNoPaidMessagesToken {
    const CONSTRUCTOR_ID: u32 = 0x35a7c6ca;
}
impl crate::Serializable for ImportNoPaidMessagesToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.token.serialize(buf);
    }
}
impl crate::RemoteCall for ImportNoPaidMessagesToken {
    type Return = crate::enums::User;
}

