#[derive(Clone, Debug, PartialEq)]
pub struct GetCollectibleInfo {
    pub collectible: crate::enums::InputCollectible,
}
impl crate::Identifiable for GetCollectibleInfo {
    const CONSTRUCTOR_ID: u32 = 0xbe1e85ba;
}
impl crate::Serializable for GetCollectibleInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.collectible.serialize(buf);
    }
}
impl crate::RemoteCall for GetCollectibleInfo {
    type Return = crate::enums::fragment::CollectibleInfo;
}

