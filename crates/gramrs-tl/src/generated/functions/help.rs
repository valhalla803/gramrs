#[derive(Clone, Debug, PartialEq)]
pub struct GetConfig {}
impl crate::Identifiable for GetConfig {
    const CONSTRUCTOR_ID: u32 = 0xc4f9186b;
}
impl crate::Serializable for GetConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetConfig {
    type Return = crate::enums::Config;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetNearestDc {}
impl crate::Identifiable for GetNearestDc {
    const CONSTRUCTOR_ID: u32 = 0x1fb33026;
}
impl crate::Serializable for GetNearestDc {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetNearestDc {
    type Return = crate::enums::NearestDc;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAppUpdate {
    pub source: String,
}
impl crate::Identifiable for GetAppUpdate {
    const CONSTRUCTOR_ID: u32 = 0x522d5a7d;
}
impl crate::Serializable for GetAppUpdate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.source.serialize(buf);
    }
}
impl crate::RemoteCall for GetAppUpdate {
    type Return = crate::enums::help::AppUpdate;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetInviteText {}
impl crate::Identifiable for GetInviteText {
    const CONSTRUCTOR_ID: u32 = 0x4d392343;
}
impl crate::Serializable for GetInviteText {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetInviteText {
    type Return = crate::enums::help::InviteText;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSupport {}
impl crate::Identifiable for GetSupport {
    const CONSTRUCTOR_ID: u32 = 0x9cdf08cd;
}
impl crate::Serializable for GetSupport {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetSupport {
    type Return = crate::enums::help::Support;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotUpdatesStatus {
    pub pending_updates_count: i32,
    pub message: String,
}
impl crate::Identifiable for SetBotUpdatesStatus {
    const CONSTRUCTOR_ID: u32 = 0xec22cfcd;
}
impl crate::Serializable for SetBotUpdatesStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.pending_updates_count.serialize(buf);
        self.message.serialize(buf);
    }
}
impl crate::RemoteCall for SetBotUpdatesStatus {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCdnConfig {}
impl crate::Identifiable for GetCdnConfig {
    const CONSTRUCTOR_ID: u32 = 0x52029342;
}
impl crate::Serializable for GetCdnConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetCdnConfig {
    type Return = crate::enums::CdnConfig;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetRecentMeUrls {
    pub referer: String,
}
impl crate::Identifiable for GetRecentMeUrls {
    const CONSTRUCTOR_ID: u32 = 0x3dc0f114;
}
impl crate::Serializable for GetRecentMeUrls {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.referer.serialize(buf);
    }
}
impl crate::RemoteCall for GetRecentMeUrls {
    type Return = crate::enums::help::RecentMeUrls;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTermsOfServiceUpdate {}
impl crate::Identifiable for GetTermsOfServiceUpdate {
    const CONSTRUCTOR_ID: u32 = 0x2ca51fd1;
}
impl crate::Serializable for GetTermsOfServiceUpdate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetTermsOfServiceUpdate {
    type Return = crate::enums::help::TermsOfServiceUpdate;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcceptTermsOfService {
    pub id: crate::enums::DataJSON,
}
impl crate::Identifiable for AcceptTermsOfService {
    const CONSTRUCTOR_ID: u32 = 0xee72f79a;
}
impl crate::Serializable for AcceptTermsOfService {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for AcceptTermsOfService {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDeepLinkInfo {
    pub path: String,
}
impl crate::Identifiable for GetDeepLinkInfo {
    const CONSTRUCTOR_ID: u32 = 0x3fedc75f;
}
impl crate::Serializable for GetDeepLinkInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.path.serialize(buf);
    }
}
impl crate::RemoteCall for GetDeepLinkInfo {
    type Return = crate::enums::help::DeepLinkInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAppConfig {
    pub hash: i32,
}
impl crate::Identifiable for GetAppConfig {
    const CONSTRUCTOR_ID: u32 = 0x61e3f854;
}
impl crate::Serializable for GetAppConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetAppConfig {
    type Return = crate::enums::help::AppConfig;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveAppLog {
    pub events: Vec<crate::enums::InputAppEvent>,
}
impl crate::Identifiable for SaveAppLog {
    const CONSTRUCTOR_ID: u32 = 0x6f02f748;
}
impl crate::Serializable for SaveAppLog {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.events.serialize(buf);
    }
}
impl crate::RemoteCall for SaveAppLog {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPassportConfig {
    pub hash: i32,
}
impl crate::Identifiable for GetPassportConfig {
    const CONSTRUCTOR_ID: u32 = 0xc661ad08;
}
impl crate::Serializable for GetPassportConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetPassportConfig {
    type Return = crate::enums::help::PassportConfig;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSupportName {}
impl crate::Identifiable for GetSupportName {
    const CONSTRUCTOR_ID: u32 = 0xd360e72c;
}
impl crate::Serializable for GetSupportName {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetSupportName {
    type Return = crate::enums::help::SupportName;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetUserInfo {
    pub user_id: crate::enums::InputUser,
}
impl crate::Identifiable for GetUserInfo {
    const CONSTRUCTOR_ID: u32 = 0x038a08d3;
}
impl crate::Serializable for GetUserInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetUserInfo {
    type Return = crate::enums::help::UserInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditUserInfo {
    pub user_id: crate::enums::InputUser,
    pub message: String,
    pub entities: Vec<crate::enums::MessageEntity>,
}
impl crate::Identifiable for EditUserInfo {
    const CONSTRUCTOR_ID: u32 = 0x66b91b70;
}
impl crate::Serializable for EditUserInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.message.serialize(buf);
        self.entities.serialize(buf);
    }
}
impl crate::RemoteCall for EditUserInfo {
    type Return = crate::enums::help::UserInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPromoData {}
impl crate::Identifiable for GetPromoData {
    const CONSTRUCTOR_ID: u32 = 0xc0977421;
}
impl crate::Serializable for GetPromoData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetPromoData {
    type Return = crate::enums::help::PromoData;
}

#[derive(Clone, Debug, PartialEq)]
pub struct HidePromoData {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for HidePromoData {
    const CONSTRUCTOR_ID: u32 = 0x1e251c95;
}
impl crate::Serializable for HidePromoData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for HidePromoData {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DismissSuggestion {
    pub peer: crate::enums::InputPeer,
    pub suggestion: String,
}
impl crate::Identifiable for DismissSuggestion {
    const CONSTRUCTOR_ID: u32 = 0xf50dbaa1;
}
impl crate::Serializable for DismissSuggestion {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.suggestion.serialize(buf);
    }
}
impl crate::RemoteCall for DismissSuggestion {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCountriesList {
    pub lang_code: String,
    pub hash: i32,
}
impl crate::Identifiable for GetCountriesList {
    const CONSTRUCTOR_ID: u32 = 0x735787a8;
}
impl crate::Serializable for GetCountriesList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.lang_code.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetCountriesList {
    type Return = crate::enums::help::CountriesList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPremiumPromo {}
impl crate::Identifiable for GetPremiumPromo {
    const CONSTRUCTOR_ID: u32 = 0xb81b93d4;
}
impl crate::Serializable for GetPremiumPromo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetPremiumPromo {
    type Return = crate::enums::help::PremiumPromo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPeerColors {
    pub hash: i32,
}
impl crate::Identifiable for GetPeerColors {
    const CONSTRUCTOR_ID: u32 = 0xda80f42f;
}
impl crate::Serializable for GetPeerColors {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetPeerColors {
    type Return = crate::enums::help::PeerColors;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPeerProfileColors {
    pub hash: i32,
}
impl crate::Identifiable for GetPeerProfileColors {
    const CONSTRUCTOR_ID: u32 = 0xabcfa9fd;
}
impl crate::Serializable for GetPeerProfileColors {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetPeerProfileColors {
    type Return = crate::enums::help::PeerColors;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTimezonesList {
    pub hash: i32,
}
impl crate::Identifiable for GetTimezonesList {
    const CONSTRUCTOR_ID: u32 = 0x49b30240;
}
impl crate::Serializable for GetTimezonesList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetTimezonesList {
    type Return = crate::enums::help::TimezonesList;
}

