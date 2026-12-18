#[derive(Clone, Debug, PartialEq)]
pub enum EligibilityToJoin {
    EligibleToJoin(Box<crate::types::smsjobs::EligibleToJoin>),
}
impl crate::Serializable for EligibilityToJoin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EligibleToJoin(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EligibilityToJoin {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdc8b44cf => Ok(Self::EligibleToJoin(Box::new(<crate::types::smsjobs::EligibleToJoin>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::smsjobs::EligibleToJoin> for EligibilityToJoin {
    fn from(v: crate::types::smsjobs::EligibleToJoin) -> Self { Self::EligibleToJoin(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Status(Box<crate::types::smsjobs::Status>),
}
impl crate::Serializable for Status {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Status(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Status {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2aee9191 => Ok(Self::Status(Box::new(<crate::types::smsjobs::Status>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::smsjobs::Status> for Status {
    fn from(v: crate::types::smsjobs::Status) -> Self { Self::Status(Box::new(v)) }
}

