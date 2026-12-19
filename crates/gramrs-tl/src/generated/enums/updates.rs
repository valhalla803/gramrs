#[derive(Clone, Debug, PartialEq)]
pub enum ChannelDifference {
    ChannelDifferenceEmpty(Box<crate::types::updates::ChannelDifferenceEmpty>),
    ChannelDifferenceTooLong(Box<crate::types::updates::ChannelDifferenceTooLong>),
    ChannelDifference(Box<crate::types::updates::ChannelDifference>),
}
impl crate::Serializable for ChannelDifference {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChannelDifferenceEmpty(v) => v.serialize(buf),
            Self::ChannelDifferenceTooLong(v) => v.serialize(buf),
            Self::ChannelDifference(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChannelDifference {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3e11affb => Ok(Self::ChannelDifferenceEmpty(Box::new(<crate::types::updates::ChannelDifferenceEmpty>::deserialize(buf)?))),
            0x15b37781 => Ok(Self::ChannelDifferenceTooLong(Box::new(<crate::types::updates::ChannelDifferenceTooLong>::deserialize(buf)?))),
            0xd29de13d => Ok(Self::ChannelDifference(Box::new(<crate::types::updates::ChannelDifference>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::updates::ChannelDifferenceEmpty> for ChannelDifference {
    fn from(v: crate::types::updates::ChannelDifferenceEmpty) -> Self { Self::ChannelDifferenceEmpty(Box::new(v)) }
}
impl From<crate::types::updates::ChannelDifferenceTooLong> for ChannelDifference {
    fn from(v: crate::types::updates::ChannelDifferenceTooLong) -> Self { Self::ChannelDifferenceTooLong(Box::new(v)) }
}
impl From<crate::types::updates::ChannelDifference> for ChannelDifference {
    fn from(v: crate::types::updates::ChannelDifference) -> Self { Self::ChannelDifference(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Difference {
    DifferenceEmpty(Box<crate::types::updates::DifferenceEmpty>),
    Difference(Box<crate::types::updates::Difference>),
    DifferenceSlice(Box<crate::types::updates::DifferenceSlice>),
    DifferenceTooLong(Box<crate::types::updates::DifferenceTooLong>),
}
impl crate::Serializable for Difference {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DifferenceEmpty(v) => v.serialize(buf),
            Self::Difference(v) => v.serialize(buf),
            Self::DifferenceSlice(v) => v.serialize(buf),
            Self::DifferenceTooLong(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Difference {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5d75a138 => Ok(Self::DifferenceEmpty(Box::new(<crate::types::updates::DifferenceEmpty>::deserialize(buf)?))),
            0xb78fca40 => Ok(Self::Difference(Box::new(<crate::types::updates::Difference>::deserialize(buf)?))),
            0x07c52f53 => Ok(Self::DifferenceSlice(Box::new(<crate::types::updates::DifferenceSlice>::deserialize(buf)?))),
            0x4afe8f6d => Ok(Self::DifferenceTooLong(Box::new(<crate::types::updates::DifferenceTooLong>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::updates::DifferenceEmpty> for Difference {
    fn from(v: crate::types::updates::DifferenceEmpty) -> Self { Self::DifferenceEmpty(Box::new(v)) }
}
impl From<crate::types::updates::Difference> for Difference {
    fn from(v: crate::types::updates::Difference) -> Self { Self::Difference(Box::new(v)) }
}
impl From<crate::types::updates::DifferenceSlice> for Difference {
    fn from(v: crate::types::updates::DifferenceSlice) -> Self { Self::DifferenceSlice(Box::new(v)) }
}
impl From<crate::types::updates::DifferenceTooLong> for Difference {
    fn from(v: crate::types::updates::DifferenceTooLong) -> Self { Self::DifferenceTooLong(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    State(Box<crate::types::updates::State>),
}
impl crate::Serializable for State {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::State(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for State {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa56c2a3e => Ok(Self::State(Box::new(<crate::types::updates::State>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::updates::State> for State {
    fn from(v: crate::types::updates::State) -> Self { Self::State(Box::new(v)) }
}

