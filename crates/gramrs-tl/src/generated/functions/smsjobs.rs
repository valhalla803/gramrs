#[derive(Clone, Debug, PartialEq)]
pub struct IsEligibleToJoin {}
impl crate::Identifiable for IsEligibleToJoin {
    const CONSTRUCTOR_ID: u32 = 0x0edc39d0;
}
impl crate::Serializable for IsEligibleToJoin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for IsEligibleToJoin {
    type Return = crate::enums::smsjobs::EligibilityToJoin;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Join {}
impl crate::Identifiable for Join {
    const CONSTRUCTOR_ID: u32 = 0xa74ece2d;
}
impl crate::Serializable for Join {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for Join {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Leave {}
impl crate::Identifiable for Leave {
    const CONSTRUCTOR_ID: u32 = 0x9898ad73;
}
impl crate::Serializable for Leave {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for Leave {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateSettings {
    pub allow_international: bool,
}
impl crate::Identifiable for UpdateSettings {
    const CONSTRUCTOR_ID: u32 = 0x093fa0bf;
}
impl crate::Serializable for UpdateSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.allow_international { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for UpdateSettings {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStatus {}
impl crate::Identifiable for GetStatus {
    const CONSTRUCTOR_ID: u32 = 0x10a698e8;
}
impl crate::Serializable for GetStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetStatus {
    type Return = crate::enums::smsjobs::Status;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSmsJob {
    pub job_id: String,
}
impl crate::Identifiable for GetSmsJob {
    const CONSTRUCTOR_ID: u32 = 0x778d902f;
}
impl crate::Serializable for GetSmsJob {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.job_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetSmsJob {
    type Return = crate::enums::SmsJob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct FinishJob {
    pub job_id: String,
    pub error: Option<String>,
}
impl crate::Identifiable for FinishJob {
    const CONSTRUCTOR_ID: u32 = 0x4f1ebf24;
}
impl crate::Serializable for FinishJob {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.error.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.job_id.serialize(buf);
        if let Some(ref v) = self.error { v.serialize(buf); }
    }
}
impl crate::RemoteCall for FinishJob {
    type Return = bool;
}

