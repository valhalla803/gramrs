#[derive(Clone, Debug, PartialEq)]
pub struct AppUpdate {
    pub can_not_skip: bool,
    pub id: i32,
    pub version: String,
    pub text: String,
    pub entities: Vec<crate::enums::MessageEntity>,
    pub document: Option<crate::enums::Document>,
    pub url: Option<String>,
    pub sticker: Option<crate::enums::Document>,
}
impl crate::Identifiable for AppUpdate {
    const CONSTRUCTOR_ID: u32 = 0xccbbce30;
}
impl crate::Serializable for AppUpdate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.can_not_skip { _flag_flags |= 1 << 0; }
        if self.document.is_some() { _flag_flags |= 1 << 1; }
        if self.url.is_some() { _flag_flags |= 1 << 2; }
        if self.sticker.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        self.version.serialize(buf);
        self.text.serialize(buf);
        self.entities.serialize(buf);
        if let Some(ref v) = self.document { v.serialize(buf); }
        if let Some(ref v) = self.url { v.serialize(buf); }
        if let Some(ref v) = self.sticker { v.serialize(buf); }
    }
}
impl crate::Deserializable for AppUpdate {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let can_not_skip = (_flag_flags & (1 << 0)) != 0;
        let id = <i32>::deserialize(buf)?;
        let version = <String>::deserialize(buf)?;
        let text = <String>::deserialize(buf)?;
        let entities = <Vec<crate::enums::MessageEntity>>::deserialize(buf)?;
        let document = if (_flag_flags & (1 << 1)) != 0 { Some(<crate::enums::Document>::deserialize(buf)?) } else { None };
        let url = if (_flag_flags & (1 << 2)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let sticker = if (_flag_flags & (1 << 3)) != 0 { Some(<crate::enums::Document>::deserialize(buf)?) } else { None };
        Ok(Self {
            can_not_skip,
            id,
            version,
            text,
            entities,
            document,
            url,
            sticker,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NoAppUpdate {}
impl crate::Identifiable for NoAppUpdate {
    const CONSTRUCTOR_ID: u32 = 0xc45a6536;
}
impl crate::Serializable for NoAppUpdate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for NoAppUpdate {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InviteText {
    pub message: String,
}
impl crate::Identifiable for InviteText {
    const CONSTRUCTOR_ID: u32 = 0x18cb9f78;
}
impl crate::Serializable for InviteText {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.message.serialize(buf);
    }
}
impl crate::Deserializable for InviteText {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let message = <String>::deserialize(buf)?;
        Ok(Self {
            message,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Support {
    pub phone_number: String,
    pub user: crate::enums::User,
}
impl crate::Identifiable for Support {
    const CONSTRUCTOR_ID: u32 = 0x17c6b5f6;
}
impl crate::Serializable for Support {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_number.serialize(buf);
        self.user.serialize(buf);
    }
}
impl crate::Deserializable for Support {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let phone_number = <String>::deserialize(buf)?;
        let user = <crate::enums::User>::deserialize(buf)?;
        Ok(Self {
            phone_number,
            user,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TermsOfService {
    pub popup: bool,
    pub id: crate::enums::DataJSON,
    pub text: String,
    pub entities: Vec<crate::enums::MessageEntity>,
    pub min_age_confirm: Option<i32>,
}
impl crate::Identifiable for TermsOfService {
    const CONSTRUCTOR_ID: u32 = 0x780a0310;
}
impl crate::Serializable for TermsOfService {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.popup { _flag_flags |= 1 << 0; }
        if self.min_age_confirm.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        self.text.serialize(buf);
        self.entities.serialize(buf);
        if let Some(ref v) = self.min_age_confirm { v.serialize(buf); }
    }
}
impl crate::Deserializable for TermsOfService {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let popup = (_flag_flags & (1 << 0)) != 0;
        let id = <crate::enums::DataJSON>::deserialize(buf)?;
        let text = <String>::deserialize(buf)?;
        let entities = <Vec<crate::enums::MessageEntity>>::deserialize(buf)?;
        let min_age_confirm = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        Ok(Self {
            popup,
            id,
            text,
            entities,
            min_age_confirm,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentMeUrls {
    pub urls: Vec<crate::enums::RecentMeUrl>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for RecentMeUrls {
    const CONSTRUCTOR_ID: u32 = 0x0e0310d7;
}
impl crate::Serializable for RecentMeUrls {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.urls.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for RecentMeUrls {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let urls = <Vec<crate::enums::RecentMeUrl>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            urls,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TermsOfServiceUpdateEmpty {
    pub expires: i32,
}
impl crate::Identifiable for TermsOfServiceUpdateEmpty {
    const CONSTRUCTOR_ID: u32 = 0xe3309f7f;
}
impl crate::Serializable for TermsOfServiceUpdateEmpty {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.expires.serialize(buf);
    }
}
impl crate::Deserializable for TermsOfServiceUpdateEmpty {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let expires = <i32>::deserialize(buf)?;
        Ok(Self {
            expires,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TermsOfServiceUpdate {
    pub expires: i32,
    pub terms_of_service: crate::enums::help::TermsOfService,
}
impl crate::Identifiable for TermsOfServiceUpdate {
    const CONSTRUCTOR_ID: u32 = 0x28ecf961;
}
impl crate::Serializable for TermsOfServiceUpdate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.expires.serialize(buf);
        self.terms_of_service.serialize(buf);
    }
}
impl crate::Deserializable for TermsOfServiceUpdate {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let expires = <i32>::deserialize(buf)?;
        let terms_of_service = <crate::enums::help::TermsOfService>::deserialize(buf)?;
        Ok(Self {
            expires,
            terms_of_service,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeepLinkInfoEmpty {}
impl crate::Identifiable for DeepLinkInfoEmpty {
    const CONSTRUCTOR_ID: u32 = 0x66afa166;
}
impl crate::Serializable for DeepLinkInfoEmpty {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for DeepLinkInfoEmpty {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeepLinkInfo {
    pub update_app: bool,
    pub message: String,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
}
impl crate::Identifiable for DeepLinkInfo {
    const CONSTRUCTOR_ID: u32 = 0x6a4ee832;
}
impl crate::Serializable for DeepLinkInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.update_app { _flag_flags |= 1 << 0; }
        if self.entities.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.message.serialize(buf);
        if let Some(ref v) = self.entities { v.serialize(buf); }
    }
}
impl crate::Deserializable for DeepLinkInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let update_app = (_flag_flags & (1 << 0)) != 0;
        let message = <String>::deserialize(buf)?;
        let entities = if (_flag_flags & (1 << 1)) != 0 { Some(<Vec<crate::enums::MessageEntity>>::deserialize(buf)?) } else { None };
        Ok(Self {
            update_app,
            message,
            entities,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PassportConfigNotModified {}
impl crate::Identifiable for PassportConfigNotModified {
    const CONSTRUCTOR_ID: u32 = 0xbfb9f457;
}
impl crate::Serializable for PassportConfigNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for PassportConfigNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PassportConfig {
    pub hash: i32,
    pub countries_langs: crate::enums::DataJSON,
}
impl crate::Identifiable for PassportConfig {
    const CONSTRUCTOR_ID: u32 = 0xa098d6af;
}
impl crate::Serializable for PassportConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.countries_langs.serialize(buf);
    }
}
impl crate::Deserializable for PassportConfig {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i32>::deserialize(buf)?;
        let countries_langs = <crate::enums::DataJSON>::deserialize(buf)?;
        Ok(Self {
            hash,
            countries_langs,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SupportName {
    pub name: String,
}
impl crate::Identifiable for SupportName {
    const CONSTRUCTOR_ID: u32 = 0x8c05f1c9;
}
impl crate::Serializable for SupportName {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.name.serialize(buf);
    }
}
impl crate::Deserializable for SupportName {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let name = <String>::deserialize(buf)?;
        Ok(Self {
            name,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UserInfoEmpty {}
impl crate::Identifiable for UserInfoEmpty {
    const CONSTRUCTOR_ID: u32 = 0xf3ae2eed;
}
impl crate::Serializable for UserInfoEmpty {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for UserInfoEmpty {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UserInfo {
    pub message: String,
    pub entities: Vec<crate::enums::MessageEntity>,
    pub author: String,
    pub date: i32,
}
impl crate::Identifiable for UserInfo {
    const CONSTRUCTOR_ID: u32 = 0x01eb3758;
}
impl crate::Serializable for UserInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.message.serialize(buf);
        self.entities.serialize(buf);
        self.author.serialize(buf);
        self.date.serialize(buf);
    }
}
impl crate::Deserializable for UserInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let message = <String>::deserialize(buf)?;
        let entities = <Vec<crate::enums::MessageEntity>>::deserialize(buf)?;
        let author = <String>::deserialize(buf)?;
        let date = <i32>::deserialize(buf)?;
        Ok(Self {
            message,
            entities,
            author,
            date,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PromoDataEmpty {
    pub expires: i32,
}
impl crate::Identifiable for PromoDataEmpty {
    const CONSTRUCTOR_ID: u32 = 0x98f6ac75;
}
impl crate::Serializable for PromoDataEmpty {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.expires.serialize(buf);
    }
}
impl crate::Deserializable for PromoDataEmpty {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let expires = <i32>::deserialize(buf)?;
        Ok(Self {
            expires,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PromoData {
    pub proxy: bool,
    pub expires: i32,
    pub peer: Option<crate::enums::Peer>,
    pub psa_type: Option<String>,
    pub psa_message: Option<String>,
    pub pending_suggestions: Vec<String>,
    pub dismissed_suggestions: Vec<String>,
    pub custom_pending_suggestion: Option<crate::enums::PendingSuggestion>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PromoData {
    const CONSTRUCTOR_ID: u32 = 0x08a4d87a;
}
impl crate::Serializable for PromoData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.proxy { _flag_flags |= 1 << 0; }
        if self.peer.is_some() { _flag_flags |= 1 << 3; }
        if self.psa_type.is_some() { _flag_flags |= 1 << 1; }
        if self.psa_message.is_some() { _flag_flags |= 1 << 2; }
        if self.custom_pending_suggestion.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        self.expires.serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        if let Some(ref v) = self.psa_type { v.serialize(buf); }
        if let Some(ref v) = self.psa_message { v.serialize(buf); }
        self.pending_suggestions.serialize(buf);
        self.dismissed_suggestions.serialize(buf);
        if let Some(ref v) = self.custom_pending_suggestion { v.serialize(buf); }
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PromoData {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let proxy = (_flag_flags & (1 << 0)) != 0;
        let expires = <i32>::deserialize(buf)?;
        let peer = if (_flag_flags & (1 << 3)) != 0 { Some(<crate::enums::Peer>::deserialize(buf)?) } else { None };
        let psa_type = if (_flag_flags & (1 << 1)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let psa_message = if (_flag_flags & (1 << 2)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let pending_suggestions = <Vec<String>>::deserialize(buf)?;
        let dismissed_suggestions = <Vec<String>>::deserialize(buf)?;
        let custom_pending_suggestion = if (_flag_flags & (1 << 4)) != 0 { Some(<crate::enums::PendingSuggestion>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            proxy,
            expires,
            peer,
            psa_type,
            psa_message,
            pending_suggestions,
            dismissed_suggestions,
            custom_pending_suggestion,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CountryCode {
    pub country_code: String,
    pub prefixes: Option<Vec<String>>,
    pub patterns: Option<Vec<String>>,
}
impl crate::Identifiable for CountryCode {
    const CONSTRUCTOR_ID: u32 = 0x4203c5ef;
}
impl crate::Serializable for CountryCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.prefixes.is_some() { _flag_flags |= 1 << 0; }
        if self.patterns.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.country_code.serialize(buf);
        if let Some(ref v) = self.prefixes { v.serialize(buf); }
        if let Some(ref v) = self.patterns { v.serialize(buf); }
    }
}
impl crate::Deserializable for CountryCode {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let country_code = <String>::deserialize(buf)?;
        let prefixes = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<String>>::deserialize(buf)?) } else { None };
        let patterns = if (_flag_flags & (1 << 1)) != 0 { Some(<Vec<String>>::deserialize(buf)?) } else { None };
        Ok(Self {
            country_code,
            prefixes,
            patterns,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Country {
    pub hidden: bool,
    pub iso2: String,
    pub default_name: String,
    pub name: Option<String>,
    pub country_codes: Vec<crate::enums::help::CountryCode>,
}
impl crate::Identifiable for Country {
    const CONSTRUCTOR_ID: u32 = 0xc3878e23;
}
impl crate::Serializable for Country {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.hidden { _flag_flags |= 1 << 0; }
        if self.name.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.iso2.serialize(buf);
        self.default_name.serialize(buf);
        if let Some(ref v) = self.name { v.serialize(buf); }
        self.country_codes.serialize(buf);
    }
}
impl crate::Deserializable for Country {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let hidden = (_flag_flags & (1 << 0)) != 0;
        let iso2 = <String>::deserialize(buf)?;
        let default_name = <String>::deserialize(buf)?;
        let name = if (_flag_flags & (1 << 1)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let country_codes = <Vec<crate::enums::help::CountryCode>>::deserialize(buf)?;
        Ok(Self {
            hidden,
            iso2,
            default_name,
            name,
            country_codes,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CountriesListNotModified {}
impl crate::Identifiable for CountriesListNotModified {
    const CONSTRUCTOR_ID: u32 = 0x93cc1f32;
}
impl crate::Serializable for CountriesListNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for CountriesListNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CountriesList {
    pub countries: Vec<crate::enums::help::Country>,
    pub hash: i32,
}
impl crate::Identifiable for CountriesList {
    const CONSTRUCTOR_ID: u32 = 0x87d0759e;
}
impl crate::Serializable for CountriesList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.countries.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::Deserializable for CountriesList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let countries = <Vec<crate::enums::help::Country>>::deserialize(buf)?;
        let hash = <i32>::deserialize(buf)?;
        Ok(Self {
            countries,
            hash,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PremiumPromo {
    pub status_text: String,
    pub status_entities: Vec<crate::enums::MessageEntity>,
    pub video_sections: Vec<String>,
    pub videos: Vec<crate::enums::Document>,
    pub period_options: Vec<crate::enums::PremiumSubscriptionOption>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PremiumPromo {
    const CONSTRUCTOR_ID: u32 = 0x5334759c;
}
impl crate::Serializable for PremiumPromo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.status_text.serialize(buf);
        self.status_entities.serialize(buf);
        self.video_sections.serialize(buf);
        self.videos.serialize(buf);
        self.period_options.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PremiumPromo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let status_text = <String>::deserialize(buf)?;
        let status_entities = <Vec<crate::enums::MessageEntity>>::deserialize(buf)?;
        let video_sections = <Vec<String>>::deserialize(buf)?;
        let videos = <Vec<crate::enums::Document>>::deserialize(buf)?;
        let period_options = <Vec<crate::enums::PremiumSubscriptionOption>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            status_text,
            status_entities,
            video_sections,
            videos,
            period_options,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppConfigNotModified {}
impl crate::Identifiable for AppConfigNotModified {
    const CONSTRUCTOR_ID: u32 = 0x7cde641d;
}
impl crate::Serializable for AppConfigNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for AppConfigNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppConfig {
    pub hash: i32,
    pub config: crate::enums::JSONValue,
}
impl crate::Identifiable for AppConfig {
    const CONSTRUCTOR_ID: u32 = 0xdd18782e;
}
impl crate::Serializable for AppConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.config.serialize(buf);
    }
}
impl crate::Deserializable for AppConfig {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i32>::deserialize(buf)?;
        let config = <crate::enums::JSONValue>::deserialize(buf)?;
        Ok(Self {
            hash,
            config,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerColorSet {
    pub colors: Vec<i32>,
}
impl crate::Identifiable for PeerColorSet {
    const CONSTRUCTOR_ID: u32 = 0x26219a58;
}
impl crate::Serializable for PeerColorSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.colors.serialize(buf);
    }
}
impl crate::Deserializable for PeerColorSet {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let colors = <Vec<i32>>::deserialize(buf)?;
        Ok(Self {
            colors,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerColorProfileSet {
    pub palette_colors: Vec<i32>,
    pub bg_colors: Vec<i32>,
    pub story_colors: Vec<i32>,
}
impl crate::Identifiable for PeerColorProfileSet {
    const CONSTRUCTOR_ID: u32 = 0x767d61eb;
}
impl crate::Serializable for PeerColorProfileSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.palette_colors.serialize(buf);
        self.bg_colors.serialize(buf);
        self.story_colors.serialize(buf);
    }
}
impl crate::Deserializable for PeerColorProfileSet {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let palette_colors = <Vec<i32>>::deserialize(buf)?;
        let bg_colors = <Vec<i32>>::deserialize(buf)?;
        let story_colors = <Vec<i32>>::deserialize(buf)?;
        Ok(Self {
            palette_colors,
            bg_colors,
            story_colors,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerColorOption {
    pub hidden: bool,
    pub color_id: i32,
    pub colors: Option<crate::enums::help::PeerColorSet>,
    pub dark_colors: Option<crate::enums::help::PeerColorSet>,
    pub channel_min_level: Option<i32>,
    pub group_min_level: Option<i32>,
}
impl crate::Identifiable for PeerColorOption {
    const CONSTRUCTOR_ID: u32 = 0xadec6ebe;
}
impl crate::Serializable for PeerColorOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.hidden { _flag_flags |= 1 << 0; }
        if self.colors.is_some() { _flag_flags |= 1 << 1; }
        if self.dark_colors.is_some() { _flag_flags |= 1 << 2; }
        if self.channel_min_level.is_some() { _flag_flags |= 1 << 3; }
        if self.group_min_level.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        self.color_id.serialize(buf);
        if let Some(ref v) = self.colors { v.serialize(buf); }
        if let Some(ref v) = self.dark_colors { v.serialize(buf); }
        if let Some(ref v) = self.channel_min_level { v.serialize(buf); }
        if let Some(ref v) = self.group_min_level { v.serialize(buf); }
    }
}
impl crate::Deserializable for PeerColorOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let hidden = (_flag_flags & (1 << 0)) != 0;
        let color_id = <i32>::deserialize(buf)?;
        let colors = if (_flag_flags & (1 << 1)) != 0 { Some(<crate::enums::help::PeerColorSet>::deserialize(buf)?) } else { None };
        let dark_colors = if (_flag_flags & (1 << 2)) != 0 { Some(<crate::enums::help::PeerColorSet>::deserialize(buf)?) } else { None };
        let channel_min_level = if (_flag_flags & (1 << 3)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let group_min_level = if (_flag_flags & (1 << 4)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        Ok(Self {
            hidden,
            color_id,
            colors,
            dark_colors,
            channel_min_level,
            group_min_level,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerColorsNotModified {}
impl crate::Identifiable for PeerColorsNotModified {
    const CONSTRUCTOR_ID: u32 = 0x2ba1f5ce;
}
impl crate::Serializable for PeerColorsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for PeerColorsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerColors {
    pub hash: i32,
    pub colors: Vec<crate::enums::help::PeerColorOption>,
}
impl crate::Identifiable for PeerColors {
    const CONSTRUCTOR_ID: u32 = 0x00f8ed08;
}
impl crate::Serializable for PeerColors {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.colors.serialize(buf);
    }
}
impl crate::Deserializable for PeerColors {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i32>::deserialize(buf)?;
        let colors = <Vec<crate::enums::help::PeerColorOption>>::deserialize(buf)?;
        Ok(Self {
            hash,
            colors,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimezonesListNotModified {}
impl crate::Identifiable for TimezonesListNotModified {
    const CONSTRUCTOR_ID: u32 = 0x970708cc;
}
impl crate::Serializable for TimezonesListNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for TimezonesListNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimezonesList {
    pub timezones: Vec<crate::enums::Timezone>,
    pub hash: i32,
}
impl crate::Identifiable for TimezonesList {
    const CONSTRUCTOR_ID: u32 = 0x7b74ed71;
}
impl crate::Serializable for TimezonesList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.timezones.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::Deserializable for TimezonesList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let timezones = <Vec<crate::enums::Timezone>>::deserialize(buf)?;
        let hash = <i32>::deserialize(buf)?;
        Ok(Self {
            timezones,
            hash,
        })
    }
}

