#[derive(Clone, Debug, PartialEq)]
pub struct CreateStickerSet {
    pub masks: bool,
    pub emojis: bool,
    pub text_color: bool,
    pub user_id: crate::enums::InputUser,
    pub title: String,
    pub short_name: String,
    pub thumb: Option<crate::enums::InputDocument>,
    pub stickers: Vec<crate::enums::InputStickerSetItem>,
    pub software: Option<String>,
}
impl crate::Identifiable for CreateStickerSet {
    const CONSTRUCTOR_ID: u32 = 0x9021ab67;
}
impl crate::Serializable for CreateStickerSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.masks { _flag_flags |= 1 << 0; }
        if self.emojis { _flag_flags |= 1 << 5; }
        if self.text_color { _flag_flags |= 1 << 6; }
        if self.thumb.is_some() { _flag_flags |= 1 << 2; }
        if self.software.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.user_id.serialize(buf);
        self.title.serialize(buf);
        self.short_name.serialize(buf);
        if let Some(ref v) = self.thumb { v.serialize(buf); }
        self.stickers.serialize(buf);
        if let Some(ref v) = self.software { v.serialize(buf); }
    }
}
impl crate::RemoteCall for CreateStickerSet {
    type Return = crate::enums::messages::StickerSet;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RemoveStickerFromSet {
    pub sticker: crate::enums::InputDocument,
}
impl crate::Identifiable for RemoveStickerFromSet {
    const CONSTRUCTOR_ID: u32 = 0xf7760f51;
}
impl crate::Serializable for RemoveStickerFromSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.sticker.serialize(buf);
    }
}
impl crate::RemoteCall for RemoveStickerFromSet {
    type Return = crate::enums::messages::StickerSet;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChangeStickerPosition {
    pub sticker: crate::enums::InputDocument,
    pub position: i32,
}
impl crate::Identifiable for ChangeStickerPosition {
    const CONSTRUCTOR_ID: u32 = 0xffb6d4ca;
}
impl crate::Serializable for ChangeStickerPosition {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.sticker.serialize(buf);
        self.position.serialize(buf);
    }
}
impl crate::RemoteCall for ChangeStickerPosition {
    type Return = crate::enums::messages::StickerSet;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AddStickerToSet {
    pub stickerset: crate::enums::InputStickerSet,
    pub sticker: crate::enums::InputStickerSetItem,
}
impl crate::Identifiable for AddStickerToSet {
    const CONSTRUCTOR_ID: u32 = 0x8653febe;
}
impl crate::Serializable for AddStickerToSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stickerset.serialize(buf);
        self.sticker.serialize(buf);
    }
}
impl crate::RemoteCall for AddStickerToSet {
    type Return = crate::enums::messages::StickerSet;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetStickerSetThumb {
    pub stickerset: crate::enums::InputStickerSet,
    pub thumb: Option<crate::enums::InputDocument>,
    pub thumb_document_id: Option<i64>,
}
impl crate::Identifiable for SetStickerSetThumb {
    const CONSTRUCTOR_ID: u32 = 0xa76a5392;
}
impl crate::Serializable for SetStickerSetThumb {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.thumb.is_some() { _flag_flags |= 1 << 0; }
        if self.thumb_document_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.stickerset.serialize(buf);
        if let Some(ref v) = self.thumb { v.serialize(buf); }
        if let Some(ref v) = self.thumb_document_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetStickerSetThumb {
    type Return = crate::enums::messages::StickerSet;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckShortName {
    pub short_name: String,
}
impl crate::Identifiable for CheckShortName {
    const CONSTRUCTOR_ID: u32 = 0x284b3639;
}
impl crate::Serializable for CheckShortName {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.short_name.serialize(buf);
    }
}
impl crate::RemoteCall for CheckShortName {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SuggestShortName {
    pub title: String,
}
impl crate::Identifiable for SuggestShortName {
    const CONSTRUCTOR_ID: u32 = 0x4dafc503;
}
impl crate::Serializable for SuggestShortName {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.title.serialize(buf);
    }
}
impl crate::RemoteCall for SuggestShortName {
    type Return = crate::enums::stickers::SuggestedShortName;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChangeSticker {
    pub sticker: crate::enums::InputDocument,
    pub emoji: Option<String>,
    pub mask_coords: Option<crate::enums::MaskCoords>,
    pub keywords: Option<String>,
}
impl crate::Identifiable for ChangeSticker {
    const CONSTRUCTOR_ID: u32 = 0xf5537ebc;
}
impl crate::Serializable for ChangeSticker {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.emoji.is_some() { _flag_flags |= 1 << 0; }
        if self.mask_coords.is_some() { _flag_flags |= 1 << 1; }
        if self.keywords.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.sticker.serialize(buf);
        if let Some(ref v) = self.emoji { v.serialize(buf); }
        if let Some(ref v) = self.mask_coords { v.serialize(buf); }
        if let Some(ref v) = self.keywords { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ChangeSticker {
    type Return = crate::enums::messages::StickerSet;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenameStickerSet {
    pub stickerset: crate::enums::InputStickerSet,
    pub title: String,
}
impl crate::Identifiable for RenameStickerSet {
    const CONSTRUCTOR_ID: u32 = 0x124b1c00;
}
impl crate::Serializable for RenameStickerSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stickerset.serialize(buf);
        self.title.serialize(buf);
    }
}
impl crate::RemoteCall for RenameStickerSet {
    type Return = crate::enums::messages::StickerSet;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteStickerSet {
    pub stickerset: crate::enums::InputStickerSet,
}
impl crate::Identifiable for DeleteStickerSet {
    const CONSTRUCTOR_ID: u32 = 0x87704394;
}
impl crate::Serializable for DeleteStickerSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stickerset.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteStickerSet {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReplaceSticker {
    pub sticker: crate::enums::InputDocument,
    pub new_sticker: crate::enums::InputStickerSetItem,
}
impl crate::Identifiable for ReplaceSticker {
    const CONSTRUCTOR_ID: u32 = 0x4696459a;
}
impl crate::Serializable for ReplaceSticker {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.sticker.serialize(buf);
        self.new_sticker.serialize(buf);
    }
}
impl crate::RemoteCall for ReplaceSticker {
    type Return = crate::enums::messages::StickerSet;
}

