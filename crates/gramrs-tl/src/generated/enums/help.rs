#[derive(Clone, Debug, PartialEq)]
pub enum AppConfig {
    AppConfigNotModified,
    AppConfig(Box<crate::types::help::AppConfig>),
}
impl crate::Serializable for AppConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AppConfigNotModified => 0x7cde641du32.serialize(buf),
            Self::AppConfig(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AppConfig {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7cde641d => Ok(Self::AppConfigNotModified),
            0xdd18782e => Ok(Self::AppConfig(Box::new(<crate::types::help::AppConfig>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::AppConfigNotModified> for AppConfig {
    fn from(_: crate::types::help::AppConfigNotModified) -> Self { Self::AppConfigNotModified }
}
impl From<crate::types::help::AppConfig> for AppConfig {
    fn from(v: crate::types::help::AppConfig) -> Self { Self::AppConfig(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AppUpdate {
    AppUpdate(Box<crate::types::help::AppUpdate>),
    NoAppUpdate,
}
impl crate::Serializable for AppUpdate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AppUpdate(v) => v.serialize(buf),
            Self::NoAppUpdate => 0xc45a6536u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for AppUpdate {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xccbbce30 => Ok(Self::AppUpdate(Box::new(<crate::types::help::AppUpdate>::deserialize(buf)?))),
            0xc45a6536 => Ok(Self::NoAppUpdate),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::AppUpdate> for AppUpdate {
    fn from(v: crate::types::help::AppUpdate) -> Self { Self::AppUpdate(Box::new(v)) }
}
impl From<crate::types::help::NoAppUpdate> for AppUpdate {
    fn from(_: crate::types::help::NoAppUpdate) -> Self { Self::NoAppUpdate }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CountriesList {
    CountriesListNotModified,
    CountriesList(Box<crate::types::help::CountriesList>),
}
impl crate::Serializable for CountriesList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CountriesListNotModified => 0x93cc1f32u32.serialize(buf),
            Self::CountriesList(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CountriesList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x93cc1f32 => Ok(Self::CountriesListNotModified),
            0x87d0759e => Ok(Self::CountriesList(Box::new(<crate::types::help::CountriesList>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::CountriesListNotModified> for CountriesList {
    fn from(_: crate::types::help::CountriesListNotModified) -> Self { Self::CountriesListNotModified }
}
impl From<crate::types::help::CountriesList> for CountriesList {
    fn from(v: crate::types::help::CountriesList) -> Self { Self::CountriesList(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Country {
    Country(Box<crate::types::help::Country>),
}
impl crate::Serializable for Country {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Country(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Country {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc3878e23 => Ok(Self::Country(Box::new(<crate::types::help::Country>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::Country> for Country {
    fn from(v: crate::types::help::Country) -> Self { Self::Country(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CountryCode {
    CountryCode(Box<crate::types::help::CountryCode>),
}
impl crate::Serializable for CountryCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CountryCode(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CountryCode {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4203c5ef => Ok(Self::CountryCode(Box::new(<crate::types::help::CountryCode>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::CountryCode> for CountryCode {
    fn from(v: crate::types::help::CountryCode) -> Self { Self::CountryCode(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DeepLinkInfo {
    DeepLinkInfoEmpty,
    DeepLinkInfo(Box<crate::types::help::DeepLinkInfo>),
}
impl crate::Serializable for DeepLinkInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DeepLinkInfoEmpty => 0x66afa166u32.serialize(buf),
            Self::DeepLinkInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DeepLinkInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x66afa166 => Ok(Self::DeepLinkInfoEmpty),
            0x6a4ee832 => Ok(Self::DeepLinkInfo(Box::new(<crate::types::help::DeepLinkInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::DeepLinkInfoEmpty> for DeepLinkInfo {
    fn from(_: crate::types::help::DeepLinkInfoEmpty) -> Self { Self::DeepLinkInfoEmpty }
}
impl From<crate::types::help::DeepLinkInfo> for DeepLinkInfo {
    fn from(v: crate::types::help::DeepLinkInfo) -> Self { Self::DeepLinkInfo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InviteText {
    InviteText(Box<crate::types::help::InviteText>),
}
impl crate::Serializable for InviteText {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InviteText(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InviteText {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x18cb9f78 => Ok(Self::InviteText(Box::new(<crate::types::help::InviteText>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::InviteText> for InviteText {
    fn from(v: crate::types::help::InviteText) -> Self { Self::InviteText(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PassportConfig {
    PassportConfigNotModified,
    PassportConfig(Box<crate::types::help::PassportConfig>),
}
impl crate::Serializable for PassportConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PassportConfigNotModified => 0xbfb9f457u32.serialize(buf),
            Self::PassportConfig(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PassportConfig {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbfb9f457 => Ok(Self::PassportConfigNotModified),
            0xa098d6af => Ok(Self::PassportConfig(Box::new(<crate::types::help::PassportConfig>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::PassportConfigNotModified> for PassportConfig {
    fn from(_: crate::types::help::PassportConfigNotModified) -> Self { Self::PassportConfigNotModified }
}
impl From<crate::types::help::PassportConfig> for PassportConfig {
    fn from(v: crate::types::help::PassportConfig) -> Self { Self::PassportConfig(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerColorOption {
    PeerColorOption(Box<crate::types::help::PeerColorOption>),
}
impl crate::Serializable for PeerColorOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerColorOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerColorOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xadec6ebe => Ok(Self::PeerColorOption(Box::new(<crate::types::help::PeerColorOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::PeerColorOption> for PeerColorOption {
    fn from(v: crate::types::help::PeerColorOption) -> Self { Self::PeerColorOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerColorSet {
    PeerColorSet(Box<crate::types::help::PeerColorSet>),
    PeerColorProfileSet(Box<crate::types::help::PeerColorProfileSet>),
}
impl crate::Serializable for PeerColorSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerColorSet(v) => v.serialize(buf),
            Self::PeerColorProfileSet(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerColorSet {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x26219a58 => Ok(Self::PeerColorSet(Box::new(<crate::types::help::PeerColorSet>::deserialize(buf)?))),
            0x767d61eb => Ok(Self::PeerColorProfileSet(Box::new(<crate::types::help::PeerColorProfileSet>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::PeerColorSet> for PeerColorSet {
    fn from(v: crate::types::help::PeerColorSet) -> Self { Self::PeerColorSet(Box::new(v)) }
}
impl From<crate::types::help::PeerColorProfileSet> for PeerColorSet {
    fn from(v: crate::types::help::PeerColorProfileSet) -> Self { Self::PeerColorProfileSet(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerColors {
    PeerColorsNotModified,
    PeerColors(Box<crate::types::help::PeerColors>),
}
impl crate::Serializable for PeerColors {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerColorsNotModified => 0x2ba1f5ceu32.serialize(buf),
            Self::PeerColors(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerColors {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2ba1f5ce => Ok(Self::PeerColorsNotModified),
            0x00f8ed08 => Ok(Self::PeerColors(Box::new(<crate::types::help::PeerColors>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::PeerColorsNotModified> for PeerColors {
    fn from(_: crate::types::help::PeerColorsNotModified) -> Self { Self::PeerColorsNotModified }
}
impl From<crate::types::help::PeerColors> for PeerColors {
    fn from(v: crate::types::help::PeerColors) -> Self { Self::PeerColors(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PremiumPromo {
    PremiumPromo(Box<crate::types::help::PremiumPromo>),
}
impl crate::Serializable for PremiumPromo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PremiumPromo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PremiumPromo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5334759c => Ok(Self::PremiumPromo(Box::new(<crate::types::help::PremiumPromo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::PremiumPromo> for PremiumPromo {
    fn from(v: crate::types::help::PremiumPromo) -> Self { Self::PremiumPromo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PromoData {
    PromoDataEmpty(Box<crate::types::help::PromoDataEmpty>),
    PromoData(Box<crate::types::help::PromoData>),
}
impl crate::Serializable for PromoData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PromoDataEmpty(v) => v.serialize(buf),
            Self::PromoData(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PromoData {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x98f6ac75 => Ok(Self::PromoDataEmpty(Box::new(<crate::types::help::PromoDataEmpty>::deserialize(buf)?))),
            0x08a4d87a => Ok(Self::PromoData(Box::new(<crate::types::help::PromoData>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::PromoDataEmpty> for PromoData {
    fn from(v: crate::types::help::PromoDataEmpty) -> Self { Self::PromoDataEmpty(Box::new(v)) }
}
impl From<crate::types::help::PromoData> for PromoData {
    fn from(v: crate::types::help::PromoData) -> Self { Self::PromoData(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RecentMeUrls {
    RecentMeUrls(Box<crate::types::help::RecentMeUrls>),
}
impl crate::Serializable for RecentMeUrls {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::RecentMeUrls(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RecentMeUrls {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0e0310d7 => Ok(Self::RecentMeUrls(Box::new(<crate::types::help::RecentMeUrls>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::RecentMeUrls> for RecentMeUrls {
    fn from(v: crate::types::help::RecentMeUrls) -> Self { Self::RecentMeUrls(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Support {
    Support(Box<crate::types::help::Support>),
}
impl crate::Serializable for Support {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Support(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Support {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x17c6b5f6 => Ok(Self::Support(Box::new(<crate::types::help::Support>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::Support> for Support {
    fn from(v: crate::types::help::Support) -> Self { Self::Support(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SupportName {
    SupportName(Box<crate::types::help::SupportName>),
}
impl crate::Serializable for SupportName {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SupportName(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SupportName {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8c05f1c9 => Ok(Self::SupportName(Box::new(<crate::types::help::SupportName>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::SupportName> for SupportName {
    fn from(v: crate::types::help::SupportName) -> Self { Self::SupportName(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TermsOfService {
    TermsOfService(Box<crate::types::help::TermsOfService>),
}
impl crate::Serializable for TermsOfService {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TermsOfService(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TermsOfService {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x780a0310 => Ok(Self::TermsOfService(Box::new(<crate::types::help::TermsOfService>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::TermsOfService> for TermsOfService {
    fn from(v: crate::types::help::TermsOfService) -> Self { Self::TermsOfService(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TermsOfServiceUpdate {
    TermsOfServiceUpdateEmpty(Box<crate::types::help::TermsOfServiceUpdateEmpty>),
    TermsOfServiceUpdate(Box<crate::types::help::TermsOfServiceUpdate>),
}
impl crate::Serializable for TermsOfServiceUpdate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TermsOfServiceUpdateEmpty(v) => v.serialize(buf),
            Self::TermsOfServiceUpdate(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TermsOfServiceUpdate {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe3309f7f => Ok(Self::TermsOfServiceUpdateEmpty(Box::new(<crate::types::help::TermsOfServiceUpdateEmpty>::deserialize(buf)?))),
            0x28ecf961 => Ok(Self::TermsOfServiceUpdate(Box::new(<crate::types::help::TermsOfServiceUpdate>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::TermsOfServiceUpdateEmpty> for TermsOfServiceUpdate {
    fn from(v: crate::types::help::TermsOfServiceUpdateEmpty) -> Self { Self::TermsOfServiceUpdateEmpty(Box::new(v)) }
}
impl From<crate::types::help::TermsOfServiceUpdate> for TermsOfServiceUpdate {
    fn from(v: crate::types::help::TermsOfServiceUpdate) -> Self { Self::TermsOfServiceUpdate(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TimezonesList {
    TimezonesListNotModified,
    TimezonesList(Box<crate::types::help::TimezonesList>),
}
impl crate::Serializable for TimezonesList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TimezonesListNotModified => 0x970708ccu32.serialize(buf),
            Self::TimezonesList(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TimezonesList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x970708cc => Ok(Self::TimezonesListNotModified),
            0x7b74ed71 => Ok(Self::TimezonesList(Box::new(<crate::types::help::TimezonesList>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::TimezonesListNotModified> for TimezonesList {
    fn from(_: crate::types::help::TimezonesListNotModified) -> Self { Self::TimezonesListNotModified }
}
impl From<crate::types::help::TimezonesList> for TimezonesList {
    fn from(v: crate::types::help::TimezonesList) -> Self { Self::TimezonesList(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UserInfo {
    UserInfoEmpty,
    UserInfo(Box<crate::types::help::UserInfo>),
}
impl crate::Serializable for UserInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UserInfoEmpty => 0xf3ae2eedu32.serialize(buf),
            Self::UserInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for UserInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf3ae2eed => Ok(Self::UserInfoEmpty),
            0x01eb3758 => Ok(Self::UserInfo(Box::new(<crate::types::help::UserInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::help::UserInfoEmpty> for UserInfo {
    fn from(_: crate::types::help::UserInfoEmpty) -> Self { Self::UserInfoEmpty }
}
impl From<crate::types::help::UserInfo> for UserInfo {
    fn from(v: crate::types::help::UserInfo) -> Self { Self::UserInfo(Box::new(v)) }
}

