#[derive(Clone, Debug, PartialEq)]
pub enum BoostsList {
    BoostsList(Box<crate::types::premium::BoostsList>),
}
impl crate::Serializable for BoostsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BoostsList(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BoostsList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x86f8613c => Ok(Self::BoostsList(Box::new(<crate::types::premium::BoostsList>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::premium::BoostsList> for BoostsList {
    fn from(v: crate::types::premium::BoostsList) -> Self { Self::BoostsList(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BoostsStatus {
    BoostsStatus(Box<crate::types::premium::BoostsStatus>),
}
impl crate::Serializable for BoostsStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BoostsStatus(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BoostsStatus {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4959427a => Ok(Self::BoostsStatus(Box::new(<crate::types::premium::BoostsStatus>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::premium::BoostsStatus> for BoostsStatus {
    fn from(v: crate::types::premium::BoostsStatus) -> Self { Self::BoostsStatus(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MyBoosts {
    MyBoosts(Box<crate::types::premium::MyBoosts>),
}
impl crate::Serializable for MyBoosts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MyBoosts(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MyBoosts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9ae228e2 => Ok(Self::MyBoosts(Box::new(<crate::types::premium::MyBoosts>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::premium::MyBoosts> for MyBoosts {
    fn from(v: crate::types::premium::MyBoosts) -> Self { Self::MyBoosts(Box::new(v)) }
}

