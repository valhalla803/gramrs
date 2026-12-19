#[derive(Clone, Debug, PartialEq)]
pub struct PerformApiRequest {
    pub post: bool,
    pub endpoint: String,
    pub query: Option<String>,
    pub payload: Option<String>,
}
impl crate::Identifiable for PerformApiRequest {
    const CONSTRUCTOR_ID: u32 = 0x8d7bdd61;
}
impl crate::Serializable for PerformApiRequest {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.post { _flag_flags |= 1 << 0; }
        if self.query.is_some() { _flag_flags |= 1 << 1; }
        if self.payload.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.endpoint.serialize(buf);
        if let Some(ref v) = self.query { v.serialize(buf); }
        if let Some(ref v) = self.payload { v.serialize(buf); }
    }
}
impl crate::RemoteCall for PerformApiRequest {
    type Return = crate::enums::toncenter::ApiResponse;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStreamingUrl {}
impl crate::Identifiable for GetStreamingUrl {
    const CONSTRUCTOR_ID: u32 = 0xcdaf63c7;
}
impl crate::Serializable for GetStreamingUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetStreamingUrl {
    type Return = crate::enums::toncenter::StreamingUrl;
}

