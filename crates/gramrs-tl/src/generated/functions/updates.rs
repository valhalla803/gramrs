#[derive(Clone, Debug, PartialEq)]
pub struct GetState {}
impl crate::Identifiable for GetState {
    const CONSTRUCTOR_ID: u32 = 0xedd4882a;
}
impl crate::Serializable for GetState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetState {
    type Return = crate::enums::updates::State;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDifference {
    pub pts: i32,
    pub pts_limit: Option<i32>,
    pub pts_total_limit: Option<i32>,
    pub date: i32,
    pub qts: i32,
    pub qts_limit: Option<i32>,
}
impl crate::Identifiable for GetDifference {
    const CONSTRUCTOR_ID: u32 = 0x19c2f763;
}
impl crate::Serializable for GetDifference {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.pts_limit.is_some() { _flag_flags |= 1 << 1; }
        if self.pts_total_limit.is_some() { _flag_flags |= 1 << 0; }
        if self.qts_limit.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.pts.serialize(buf);
        if let Some(ref v) = self.pts_limit { v.serialize(buf); }
        if let Some(ref v) = self.pts_total_limit { v.serialize(buf); }
        self.date.serialize(buf);
        self.qts.serialize(buf);
        if let Some(ref v) = self.qts_limit { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetDifference {
    type Return = crate::enums::updates::Difference;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetChannelDifference {
    pub force: bool,
    pub channel: crate::enums::InputChannel,
    pub filter: crate::enums::ChannelMessagesFilter,
    pub pts: i32,
    pub limit: i32,
}
impl crate::Identifiable for GetChannelDifference {
    const CONSTRUCTOR_ID: u32 = 0x03173d78;
}
impl crate::Serializable for GetChannelDifference {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.force { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
        self.filter.serialize(buf);
        self.pts.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetChannelDifference {
    type Return = crate::enums::updates::ChannelDifference;
}

