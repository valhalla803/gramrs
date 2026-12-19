#[derive(Clone, Debug, PartialEq)]
pub enum WelcomeMessages {
    WelcomeMessagesNotModified,
    WelcomeMessages(Box<crate::types::ephemeral::WelcomeMessages>),
}
impl crate::Serializable for WelcomeMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WelcomeMessagesNotModified => 0x59ffdb31u32.serialize(buf),
            Self::WelcomeMessages(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WelcomeMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x59ffdb31 => Ok(Self::WelcomeMessagesNotModified),
            0x104fc872 => Ok(Self::WelcomeMessages(Box::new(<crate::types::ephemeral::WelcomeMessages>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ephemeral::WelcomeMessagesNotModified> for WelcomeMessages {
    fn from(_: crate::types::ephemeral::WelcomeMessagesNotModified) -> Self { Self::WelcomeMessagesNotModified }
}
impl From<crate::types::ephemeral::WelcomeMessages> for WelcomeMessages {
    fn from(v: crate::types::ephemeral::WelcomeMessages) -> Self { Self::WelcomeMessages(Box::new(v)) }
}

