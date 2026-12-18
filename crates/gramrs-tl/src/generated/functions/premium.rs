#[derive(Clone, Debug, PartialEq)]
pub struct GetBoostsList {
    pub gifts: bool,
    pub peer: crate::enums::InputPeer,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetBoostsList {
    const CONSTRUCTOR_ID: u32 = 0x60f67660;
}
impl crate::Serializable for GetBoostsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.gifts { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetBoostsList {
    type Return = crate::enums::premium::BoostsList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMyBoosts {}
impl crate::Identifiable for GetMyBoosts {
    const CONSTRUCTOR_ID: u32 = 0x0be77b4a;
}
impl crate::Serializable for GetMyBoosts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetMyBoosts {
    type Return = crate::enums::premium::MyBoosts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ApplyBoost {
    pub slots: Option<Vec<i32>>,
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for ApplyBoost {
    const CONSTRUCTOR_ID: u32 = 0x6b7da746;
}
impl crate::Serializable for ApplyBoost {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.slots.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.slots { v.serialize(buf); }
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for ApplyBoost {
    type Return = crate::enums::premium::MyBoosts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBoostsStatus {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetBoostsStatus {
    const CONSTRUCTOR_ID: u32 = 0x042f1f61;
}
impl crate::Serializable for GetBoostsStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetBoostsStatus {
    type Return = crate::enums::premium::BoostsStatus;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetUserBoosts {
    pub peer: crate::enums::InputPeer,
    pub user_id: crate::enums::InputUser,
}
impl crate::Identifiable for GetUserBoosts {
    const CONSTRUCTOR_ID: u32 = 0x39854d1f;
}
impl crate::Serializable for GetUserBoosts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.user_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetUserBoosts {
    type Return = crate::enums::premium::BoostsList;
}

