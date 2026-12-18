#[derive(Clone, Debug, PartialEq)]
pub struct EditPeerFolders {
    pub folder_peers: Vec<crate::enums::InputFolderPeer>,
}
impl crate::Identifiable for EditPeerFolders {
    const CONSTRUCTOR_ID: u32 = 0x6847d0ab;
}
impl crate::Serializable for EditPeerFolders {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.folder_peers.serialize(buf);
    }
}
impl crate::RemoteCall for EditPeerFolders {
    type Return = crate::enums::Updates;
}

