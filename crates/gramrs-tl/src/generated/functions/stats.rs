#[derive(Clone, Debug, PartialEq)]
pub struct GetBroadcastStats {
    pub dark: bool,
    pub channel: crate::enums::InputChannel,
}
impl crate::Identifiable for GetBroadcastStats {
    const CONSTRUCTOR_ID: u32 = 0xab42441a;
}
impl crate::Serializable for GetBroadcastStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.dark { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
    }
}
impl crate::RemoteCall for GetBroadcastStats {
    type Return = crate::enums::stats::BroadcastStats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoadAsyncGraph {
    pub token: String,
    pub x: Option<i64>,
}
impl crate::Identifiable for LoadAsyncGraph {
    const CONSTRUCTOR_ID: u32 = 0x621d5fa0;
}
impl crate::Serializable for LoadAsyncGraph {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.x.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.token.serialize(buf);
        if let Some(ref v) = self.x { v.serialize(buf); }
    }
}
impl crate::RemoteCall for LoadAsyncGraph {
    type Return = crate::enums::StatsGraph;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMegagroupStats {
    pub dark: bool,
    pub channel: crate::enums::InputChannel,
}
impl crate::Identifiable for GetMegagroupStats {
    const CONSTRUCTOR_ID: u32 = 0xdcdf8607;
}
impl crate::Serializable for GetMegagroupStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.dark { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
    }
}
impl crate::RemoteCall for GetMegagroupStats {
    type Return = crate::enums::stats::MegagroupStats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMessagePublicForwards {
    pub channel: crate::enums::InputChannel,
    pub msg_id: i32,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetMessagePublicForwards {
    const CONSTRUCTOR_ID: u32 = 0x5f150144;
}
impl crate::Serializable for GetMessagePublicForwards {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.msg_id.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetMessagePublicForwards {
    type Return = crate::enums::stats::PublicForwards;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMessageStats {
    pub dark: bool,
    pub channel: crate::enums::InputChannel,
    pub msg_id: i32,
}
impl crate::Identifiable for GetMessageStats {
    const CONSTRUCTOR_ID: u32 = 0xb6e0a3f5;
}
impl crate::Serializable for GetMessageStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.dark { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetMessageStats {
    type Return = crate::enums::stats::MessageStats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStoryStats {
    pub dark: bool,
    pub peer: crate::enums::InputPeer,
    pub id: i32,
}
impl crate::Identifiable for GetStoryStats {
    const CONSTRUCTOR_ID: u32 = 0x374fef40;
}
impl crate::Serializable for GetStoryStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.dark { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetStoryStats {
    type Return = crate::enums::stats::StoryStats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStoryPublicForwards {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetStoryPublicForwards {
    const CONSTRUCTOR_ID: u32 = 0xa6437ef6;
}
impl crate::Serializable for GetStoryPublicForwards {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetStoryPublicForwards {
    type Return = crate::enums::stats::PublicForwards;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPollStats {
    pub dark: bool,
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
}
impl crate::Identifiable for GetPollStats {
    const CONSTRUCTOR_ID: u32 = 0xc27dfa68;
}
impl crate::Serializable for GetPollStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.dark { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetPollStats {
    type Return = crate::enums::stats::PollStats;
}

