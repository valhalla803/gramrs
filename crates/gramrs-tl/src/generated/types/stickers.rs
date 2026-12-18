#[derive(Clone, Debug, PartialEq)]
pub struct SuggestedShortName {
    pub short_name: String,
}
impl crate::Identifiable for SuggestedShortName {
    const CONSTRUCTOR_ID: u32 = 0x85fea03f;
}
impl crate::Serializable for SuggestedShortName {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.short_name.serialize(buf);
    }
}
impl crate::Deserializable for SuggestedShortName {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let short_name = <String>::deserialize(buf)?;
        Ok(Self {
            short_name,
        })
    }
}

