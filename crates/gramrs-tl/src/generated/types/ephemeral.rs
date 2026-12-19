#[derive(Clone, Debug, PartialEq)]
pub struct WelcomeMessagesNotModified {}
impl crate::Identifiable for WelcomeMessagesNotModified {
    const CONSTRUCTOR_ID: u32 = 0x59ffdb31;
}
impl crate::Serializable for WelcomeMessagesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for WelcomeMessagesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WelcomeMessages {
    pub hash: i64,
    pub messages: Vec<crate::enums::EphemeralMessage>,
}
impl crate::Identifiable for WelcomeMessages {
    const CONSTRUCTOR_ID: u32 = 0x104fc872;
}
impl crate::Serializable for WelcomeMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.messages.serialize(buf);
    }
}
impl crate::Deserializable for WelcomeMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let messages = <Vec<crate::enums::EphemeralMessage>>::deserialize(buf)?;
        Ok(Self {
            hash,
            messages,
        })
    }
}

