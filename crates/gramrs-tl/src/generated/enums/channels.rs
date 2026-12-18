#[derive(Clone, Debug, PartialEq)]
pub enum AdminLogResults {
    AdminLogResults(Box<crate::types::channels::AdminLogResults>),
}
impl crate::Serializable for AdminLogResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AdminLogResults(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AdminLogResults {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xed8af74d => Ok(Self::AdminLogResults(Box::new(<crate::types::channels::AdminLogResults>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::channels::AdminLogResults> for AdminLogResults {
    fn from(v: crate::types::channels::AdminLogResults) -> Self { Self::AdminLogResults(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelParticipant {
    ChannelParticipant(Box<crate::types::channels::ChannelParticipant>),
}
impl crate::Serializable for ChannelParticipant {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChannelParticipant(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChannelParticipant {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdfb80317 => Ok(Self::ChannelParticipant(Box::new(<crate::types::channels::ChannelParticipant>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::channels::ChannelParticipant> for ChannelParticipant {
    fn from(v: crate::types::channels::ChannelParticipant) -> Self { Self::ChannelParticipant(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelParticipants {
    ChannelParticipants(Box<crate::types::channels::ChannelParticipants>),
    ChannelParticipantsNotModified,
}
impl crate::Serializable for ChannelParticipants {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChannelParticipants(v) => v.serialize(buf),
            Self::ChannelParticipantsNotModified => 0xf0173fe9u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChannelParticipants {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9ab0feaf => Ok(Self::ChannelParticipants(Box::new(<crate::types::channels::ChannelParticipants>::deserialize(buf)?))),
            0xf0173fe9 => Ok(Self::ChannelParticipantsNotModified),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::channels::ChannelParticipants> for ChannelParticipants {
    fn from(v: crate::types::channels::ChannelParticipants) -> Self { Self::ChannelParticipants(Box::new(v)) }
}
impl From<crate::types::channels::ChannelParticipantsNotModified> for ChannelParticipants {
    fn from(_: crate::types::channels::ChannelParticipantsNotModified) -> Self { Self::ChannelParticipantsNotModified }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SendAsPeers {
    SendAsPeers(Box<crate::types::channels::SendAsPeers>),
}
impl crate::Serializable for SendAsPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SendAsPeers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SendAsPeers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf496b0c6 => Ok(Self::SendAsPeers(Box::new(<crate::types::channels::SendAsPeers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::channels::SendAsPeers> for SendAsPeers {
    fn from(v: crate::types::channels::SendAsPeers) -> Self { Self::SendAsPeers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SponsoredMessageReportResult {
    SponsoredMessageReportResultChooseOption(Box<crate::types::channels::SponsoredMessageReportResultChooseOption>),
    SponsoredMessageReportResultAdsHidden,
    SponsoredMessageReportResultReported,
}
impl crate::Serializable for SponsoredMessageReportResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SponsoredMessageReportResultChooseOption(v) => v.serialize(buf),
            Self::SponsoredMessageReportResultAdsHidden => 0x3e3bcf2fu32.serialize(buf),
            Self::SponsoredMessageReportResultReported => 0xad798849u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for SponsoredMessageReportResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x846f9e42 => Ok(Self::SponsoredMessageReportResultChooseOption(Box::new(<crate::types::channels::SponsoredMessageReportResultChooseOption>::deserialize(buf)?))),
            0x3e3bcf2f => Ok(Self::SponsoredMessageReportResultAdsHidden),
            0xad798849 => Ok(Self::SponsoredMessageReportResultReported),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::channels::SponsoredMessageReportResultChooseOption> for SponsoredMessageReportResult {
    fn from(v: crate::types::channels::SponsoredMessageReportResultChooseOption) -> Self { Self::SponsoredMessageReportResultChooseOption(Box::new(v)) }
}
impl From<crate::types::channels::SponsoredMessageReportResultAdsHidden> for SponsoredMessageReportResult {
    fn from(_: crate::types::channels::SponsoredMessageReportResultAdsHidden) -> Self { Self::SponsoredMessageReportResultAdsHidden }
}
impl From<crate::types::channels::SponsoredMessageReportResultReported> for SponsoredMessageReportResult {
    fn from(_: crate::types::channels::SponsoredMessageReportResultReported) -> Self { Self::SponsoredMessageReportResultReported }
}

