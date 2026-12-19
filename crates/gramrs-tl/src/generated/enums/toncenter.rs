#[derive(Clone, Debug, PartialEq)]
pub enum ApiResponse {
    ApiResponse(Box<crate::types::toncenter::ApiResponse>),
}
impl crate::Serializable for ApiResponse {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ApiResponse(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ApiResponse {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xac8dfe19 => Ok(Self::ApiResponse(Box::new(<crate::types::toncenter::ApiResponse>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::toncenter::ApiResponse> for ApiResponse {
    fn from(v: crate::types::toncenter::ApiResponse) -> Self { Self::ApiResponse(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StreamingUrl {
    StreamingUrl(Box<crate::types::toncenter::StreamingUrl>),
}
impl crate::Serializable for StreamingUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StreamingUrl(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StreamingUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x19887601 => Ok(Self::StreamingUrl(Box::new(<crate::types::toncenter::StreamingUrl>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::toncenter::StreamingUrl> for StreamingUrl {
    fn from(v: crate::types::toncenter::StreamingUrl) -> Self { Self::StreamingUrl(Box::new(v)) }
}

