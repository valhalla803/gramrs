pub mod account;
pub mod aicompose;
pub mod auth;
pub mod bots;
pub mod channels;
pub mod chatlists;
pub mod communities;
pub mod contacts;
pub mod ephemeral;
pub mod feed;
pub mod folders;
pub mod fragment;
pub mod help;
pub mod langpack;
pub mod messages;
pub mod payments;
pub mod phone;
pub mod photos;
pub mod premium;
pub mod smsjobs;
pub mod stats;
pub mod stickers;
pub mod stories;
pub mod toncenter;
pub mod updates;
pub mod upload;
pub mod users;
pub mod wallet;

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeAfterMsg {
    pub msg_id: i64,
    pub query: Vec<u8>,
}
impl crate::Identifiable for InvokeAfterMsg {
    const CONSTRUCTOR_ID: u32 = 0xcb9f372d;
}
impl crate::Serializable for InvokeAfterMsg {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.msg_id.serialize(buf);
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InvokeAfterMsg {
    type Return = crate::Blob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeAfterMsgs {
    pub msg_ids: Vec<i64>,
    pub query: Vec<u8>,
}
impl crate::Identifiable for InvokeAfterMsgs {
    const CONSTRUCTOR_ID: u32 = 0x3dc4b4f0;
}
impl crate::Serializable for InvokeAfterMsgs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.msg_ids.serialize(buf);
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InvokeAfterMsgs {
    type Return = crate::Blob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InitConnection {
    pub api_id: i32,
    pub device_model: String,
    pub system_version: String,
    pub app_version: String,
    pub system_lang_code: String,
    pub lang_pack: String,
    pub lang_code: String,
    pub proxy: Option<crate::enums::InputClientProxy>,
    pub params: Option<crate::enums::JSONValue>,
    pub query: Vec<u8>,
}
impl crate::Identifiable for InitConnection {
    const CONSTRUCTOR_ID: u32 = 0xc1cd5ea9;
}
impl crate::Serializable for InitConnection {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.proxy.is_some() { _flag_flags |= 1 << 0; }
        if self.params.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.api_id.serialize(buf);
        self.device_model.serialize(buf);
        self.system_version.serialize(buf);
        self.app_version.serialize(buf);
        self.system_lang_code.serialize(buf);
        self.lang_pack.serialize(buf);
        self.lang_code.serialize(buf);
        if let Some(ref v) = self.proxy { v.serialize(buf); }
        if let Some(ref v) = self.params { v.serialize(buf); }
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InitConnection {
    type Return = crate::Blob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeWithLayer {
    pub layer: i32,
    pub query: Vec<u8>,
}
impl crate::Identifiable for InvokeWithLayer {
    const CONSTRUCTOR_ID: u32 = 0xda9b0d0d;
}
impl crate::Serializable for InvokeWithLayer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.layer.serialize(buf);
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InvokeWithLayer {
    type Return = crate::Blob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeWithoutUpdates {
    pub query: Vec<u8>,
}
impl crate::Identifiable for InvokeWithoutUpdates {
    const CONSTRUCTOR_ID: u32 = 0xbf9459b7;
}
impl crate::Serializable for InvokeWithoutUpdates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InvokeWithoutUpdates {
    type Return = crate::Blob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeWithMessagesRange {
    pub range: crate::enums::MessageRange,
    pub query: Vec<u8>,
}
impl crate::Identifiable for InvokeWithMessagesRange {
    const CONSTRUCTOR_ID: u32 = 0x365275f2;
}
impl crate::Serializable for InvokeWithMessagesRange {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.range.serialize(buf);
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InvokeWithMessagesRange {
    type Return = crate::Blob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeWithTakeout {
    pub takeout_id: i64,
    pub query: Vec<u8>,
}
impl crate::Identifiable for InvokeWithTakeout {
    const CONSTRUCTOR_ID: u32 = 0xaca9fd2e;
}
impl crate::Serializable for InvokeWithTakeout {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.takeout_id.serialize(buf);
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InvokeWithTakeout {
    type Return = crate::Blob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeWithBusinessConnection {
    pub connection_id: String,
    pub query: Vec<u8>,
}
impl crate::Identifiable for InvokeWithBusinessConnection {
    const CONSTRUCTOR_ID: u32 = 0xdd289f8e;
}
impl crate::Serializable for InvokeWithBusinessConnection {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.connection_id.serialize(buf);
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InvokeWithBusinessConnection {
    type Return = crate::Blob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeWithGooglePlayIntegrity {
    pub nonce: String,
    pub token: String,
    pub query: Vec<u8>,
}
impl crate::Identifiable for InvokeWithGooglePlayIntegrity {
    const CONSTRUCTOR_ID: u32 = 0x1df92984;
}
impl crate::Serializable for InvokeWithGooglePlayIntegrity {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.nonce.serialize(buf);
        self.token.serialize(buf);
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InvokeWithGooglePlayIntegrity {
    type Return = crate::Blob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeWithApnsSecret {
    pub nonce: String,
    pub secret: String,
    pub query: Vec<u8>,
}
impl crate::Identifiable for InvokeWithApnsSecret {
    const CONSTRUCTOR_ID: u32 = 0x0dae54f8;
}
impl crate::Serializable for InvokeWithApnsSecret {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.nonce.serialize(buf);
        self.secret.serialize(buf);
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InvokeWithApnsSecret {
    type Return = crate::Blob;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeWithReCaptcha {
    pub token: String,
    pub query: Vec<u8>,
}
impl crate::Identifiable for InvokeWithReCaptcha {
    const CONSTRUCTOR_ID: u32 = 0xadbb0f94;
}
impl crate::Serializable for InvokeWithReCaptcha {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.token.serialize(buf);
        buf.extend_from_slice(&self.query);
    }
}
impl crate::RemoteCall for InvokeWithReCaptcha {
    type Return = crate::Blob;
}

