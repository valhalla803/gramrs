#[derive(Clone, Debug, PartialEq)]
pub struct TonesNotModified {}
impl crate::Identifiable for TonesNotModified {
    const CONSTRUCTOR_ID: u32 = 0xc1f46103;
}
impl crate::Serializable for TonesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for TonesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tones {
    pub hash: i64,
    pub tones: Vec<crate::enums::AiComposeTone>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Tones {
    const CONSTRUCTOR_ID: u32 = 0x6c9d0efe;
}
impl crate::Serializable for Tones {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.tones.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Tones {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let tones = <Vec<crate::enums::AiComposeTone>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            hash,
            tones,
            users,
        })
    }
}

