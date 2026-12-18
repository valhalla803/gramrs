#[derive(Clone, Debug, PartialEq)]
pub enum Blocked {
    Blocked(Box<crate::types::contacts::Blocked>),
    BlockedSlice(Box<crate::types::contacts::BlockedSlice>),
}
impl crate::Serializable for Blocked {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Blocked(v) => v.serialize(buf),
            Self::BlockedSlice(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Blocked {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0ade1591 => Ok(Self::Blocked(Box::new(<crate::types::contacts::Blocked>::deserialize(buf)?))),
            0xe1664194 => Ok(Self::BlockedSlice(Box::new(<crate::types::contacts::BlockedSlice>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::contacts::Blocked> for Blocked {
    fn from(v: crate::types::contacts::Blocked) -> Self { Self::Blocked(Box::new(v)) }
}
impl From<crate::types::contacts::BlockedSlice> for Blocked {
    fn from(v: crate::types::contacts::BlockedSlice) -> Self { Self::BlockedSlice(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ContactBirthdays {
    ContactBirthdays(Box<crate::types::contacts::ContactBirthdays>),
}
impl crate::Serializable for ContactBirthdays {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ContactBirthdays(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ContactBirthdays {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x114ff30d => Ok(Self::ContactBirthdays(Box::new(<crate::types::contacts::ContactBirthdays>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::contacts::ContactBirthdays> for ContactBirthdays {
    fn from(v: crate::types::contacts::ContactBirthdays) -> Self { Self::ContactBirthdays(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Contacts {
    ContactsNotModified,
    Contacts(Box<crate::types::contacts::Contacts>),
}
impl crate::Serializable for Contacts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ContactsNotModified => 0xb74ba9d2u32.serialize(buf),
            Self::Contacts(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Contacts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb74ba9d2 => Ok(Self::ContactsNotModified),
            0xeae87e42 => Ok(Self::Contacts(Box::new(<crate::types::contacts::Contacts>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::contacts::ContactsNotModified> for Contacts {
    fn from(_: crate::types::contacts::ContactsNotModified) -> Self { Self::ContactsNotModified }
}
impl From<crate::types::contacts::Contacts> for Contacts {
    fn from(v: crate::types::contacts::Contacts) -> Self { Self::Contacts(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    Found(Box<crate::types::contacts::Found>),
}
impl crate::Serializable for Found {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Found(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Found {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb3134d9d => Ok(Self::Found(Box::new(<crate::types::contacts::Found>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::contacts::Found> for Found {
    fn from(v: crate::types::contacts::Found) -> Self { Self::Found(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ImportedContacts {
    ImportedContacts(Box<crate::types::contacts::ImportedContacts>),
}
impl crate::Serializable for ImportedContacts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ImportedContacts(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ImportedContacts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x77d01c3b => Ok(Self::ImportedContacts(Box::new(<crate::types::contacts::ImportedContacts>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::contacts::ImportedContacts> for ImportedContacts {
    fn from(v: crate::types::contacts::ImportedContacts) -> Self { Self::ImportedContacts(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ResolvedPeer {
    ResolvedPeer(Box<crate::types::contacts::ResolvedPeer>),
}
impl crate::Serializable for ResolvedPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ResolvedPeer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ResolvedPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7f077ad9 => Ok(Self::ResolvedPeer(Box::new(<crate::types::contacts::ResolvedPeer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::contacts::ResolvedPeer> for ResolvedPeer {
    fn from(v: crate::types::contacts::ResolvedPeer) -> Self { Self::ResolvedPeer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SponsoredPeers {
    SponsoredPeersEmpty,
    SponsoredPeers(Box<crate::types::contacts::SponsoredPeers>),
}
impl crate::Serializable for SponsoredPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SponsoredPeersEmpty => 0xea32b4b1u32.serialize(buf),
            Self::SponsoredPeers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SponsoredPeers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xea32b4b1 => Ok(Self::SponsoredPeersEmpty),
            0xeb032884 => Ok(Self::SponsoredPeers(Box::new(<crate::types::contacts::SponsoredPeers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::contacts::SponsoredPeersEmpty> for SponsoredPeers {
    fn from(_: crate::types::contacts::SponsoredPeersEmpty) -> Self { Self::SponsoredPeersEmpty }
}
impl From<crate::types::contacts::SponsoredPeers> for SponsoredPeers {
    fn from(v: crate::types::contacts::SponsoredPeers) -> Self { Self::SponsoredPeers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TopPeers {
    TopPeersNotModified,
    TopPeers(Box<crate::types::contacts::TopPeers>),
    TopPeersDisabled,
}
impl crate::Serializable for TopPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TopPeersNotModified => 0xde266ef5u32.serialize(buf),
            Self::TopPeers(v) => v.serialize(buf),
            Self::TopPeersDisabled => 0xb52c939du32.serialize(buf),
        }
    }
}
impl crate::Deserializable for TopPeers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xde266ef5 => Ok(Self::TopPeersNotModified),
            0x70b772a8 => Ok(Self::TopPeers(Box::new(<crate::types::contacts::TopPeers>::deserialize(buf)?))),
            0xb52c939d => Ok(Self::TopPeersDisabled),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::contacts::TopPeersNotModified> for TopPeers {
    fn from(_: crate::types::contacts::TopPeersNotModified) -> Self { Self::TopPeersNotModified }
}
impl From<crate::types::contacts::TopPeers> for TopPeers {
    fn from(v: crate::types::contacts::TopPeers) -> Self { Self::TopPeers(Box::new(v)) }
}
impl From<crate::types::contacts::TopPeersDisabled> for TopPeers {
    fn from(_: crate::types::contacts::TopPeersDisabled) -> Self { Self::TopPeersDisabled }
}

