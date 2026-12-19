#[derive(Clone, Debug, PartialEq)]
pub struct ApiResponse {
    pub response: crate::enums::DataJSON,
}
impl crate::Identifiable for ApiResponse {
    const CONSTRUCTOR_ID: u32 = 0xac8dfe19;
}
impl crate::Serializable for ApiResponse {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.response.serialize(buf);
    }
}
impl crate::Deserializable for ApiResponse {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let response = <crate::enums::DataJSON>::deserialize(buf)?;
        Ok(Self {
            response,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StreamingUrl {
    pub url: String,
    pub expires: i32,
}
impl crate::Identifiable for StreamingUrl {
    const CONSTRUCTOR_ID: u32 = 0x19887601;
}
impl crate::Serializable for StreamingUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
        self.expires.serialize(buf);
    }
}
impl crate::Deserializable for StreamingUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let url = <String>::deserialize(buf)?;
        let expires = <i32>::deserialize(buf)?;
        Ok(Self {
            url,
            expires,
        })
    }
}

