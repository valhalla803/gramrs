#[derive(Clone, Debug, PartialEq)]
pub struct EligibleToJoin {
    pub terms_url: String,
    pub monthly_sent_sms: i32,
}
impl crate::Identifiable for EligibleToJoin {
    const CONSTRUCTOR_ID: u32 = 0xdc8b44cf;
}
impl crate::Serializable for EligibleToJoin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.terms_url.serialize(buf);
        self.monthly_sent_sms.serialize(buf);
    }
}
impl crate::Deserializable for EligibleToJoin {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let terms_url = <String>::deserialize(buf)?;
        let monthly_sent_sms = <i32>::deserialize(buf)?;
        Ok(Self {
            terms_url,
            monthly_sent_sms,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Status {
    pub allow_international: bool,
    pub recent_sent: i32,
    pub recent_since: i32,
    pub recent_remains: i32,
    pub total_sent: i32,
    pub total_since: i32,
    pub last_gift_slug: Option<String>,
    pub terms_url: String,
}
impl crate::Identifiable for Status {
    const CONSTRUCTOR_ID: u32 = 0x2aee9191;
}
impl crate::Serializable for Status {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.allow_international { _flag_flags |= 1 << 0; }
        if self.last_gift_slug.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.recent_sent.serialize(buf);
        self.recent_since.serialize(buf);
        self.recent_remains.serialize(buf);
        self.total_sent.serialize(buf);
        self.total_since.serialize(buf);
        if let Some(ref v) = self.last_gift_slug { v.serialize(buf); }
        self.terms_url.serialize(buf);
    }
}
impl crate::Deserializable for Status {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let allow_international = (_flag_flags & (1 << 0)) != 0;
        let recent_sent = <i32>::deserialize(buf)?;
        let recent_since = <i32>::deserialize(buf)?;
        let recent_remains = <i32>::deserialize(buf)?;
        let total_sent = <i32>::deserialize(buf)?;
        let total_since = <i32>::deserialize(buf)?;
        let last_gift_slug = if (_flag_flags & (1 << 1)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let terms_url = <String>::deserialize(buf)?;
        Ok(Self {
            allow_international,
            recent_sent,
            recent_since,
            recent_remains,
            total_sent,
            total_since,
            last_gift_slug,
            terms_url,
        })
    }
}

