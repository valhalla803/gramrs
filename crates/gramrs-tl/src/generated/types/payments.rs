#[derive(Clone, Debug, PartialEq)]
pub struct PaymentForm {
    pub can_save_credentials: bool,
    pub password_missing: bool,
    pub form_id: i64,
    pub bot_id: i64,
    pub title: String,
    pub description: String,
    pub photo: Option<crate::enums::WebDocument>,
    pub invoice: crate::enums::Invoice,
    pub provider_id: i64,
    pub url: String,
    pub native_provider: Option<String>,
    pub native_params: Option<crate::enums::DataJSON>,
    pub additional_methods: Option<Vec<crate::enums::PaymentFormMethod>>,
    pub saved_info: Option<crate::enums::PaymentRequestedInfo>,
    pub saved_credentials: Option<Vec<crate::enums::PaymentSavedCredentials>>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PaymentForm {
    const CONSTRUCTOR_ID: u32 = 0xa0058751;
}
impl crate::Serializable for PaymentForm {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.can_save_credentials { _flag_flags |= 1 << 2; }
        if self.password_missing { _flag_flags |= 1 << 3; }
        if self.photo.is_some() { _flag_flags |= 1 << 5; }
        if self.native_provider.is_some() { _flag_flags |= 1 << 4; }
        if self.native_params.is_some() { _flag_flags |= 1 << 4; }
        if self.additional_methods.is_some() { _flag_flags |= 1 << 6; }
        if self.saved_info.is_some() { _flag_flags |= 1 << 0; }
        if self.saved_credentials.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.form_id.serialize(buf);
        self.bot_id.serialize(buf);
        self.title.serialize(buf);
        self.description.serialize(buf);
        if let Some(ref v) = self.photo { v.serialize(buf); }
        self.invoice.serialize(buf);
        self.provider_id.serialize(buf);
        self.url.serialize(buf);
        if let Some(ref v) = self.native_provider { v.serialize(buf); }
        if let Some(ref v) = self.native_params { v.serialize(buf); }
        if let Some(ref v) = self.additional_methods { v.serialize(buf); }
        if let Some(ref v) = self.saved_info { v.serialize(buf); }
        if let Some(ref v) = self.saved_credentials { v.serialize(buf); }
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PaymentForm {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let can_save_credentials = (_flag_flags & (1 << 2)) != 0;
        let password_missing = (_flag_flags & (1 << 3)) != 0;
        let form_id = <i64>::deserialize(buf)?;
        let bot_id = <i64>::deserialize(buf)?;
        let title = <String>::deserialize(buf)?;
        let description = <String>::deserialize(buf)?;
        let photo = if (_flag_flags & (1 << 5)) != 0 { Some(<crate::enums::WebDocument>::deserialize(buf)?) } else { None };
        let invoice = <crate::enums::Invoice>::deserialize(buf)?;
        let provider_id = <i64>::deserialize(buf)?;
        let url = <String>::deserialize(buf)?;
        let native_provider = if (_flag_flags & (1 << 4)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let native_params = if (_flag_flags & (1 << 4)) != 0 { Some(<crate::enums::DataJSON>::deserialize(buf)?) } else { None };
        let additional_methods = if (_flag_flags & (1 << 6)) != 0 { Some(<Vec<crate::enums::PaymentFormMethod>>::deserialize(buf)?) } else { None };
        let saved_info = if (_flag_flags & (1 << 0)) != 0 { Some(<crate::enums::PaymentRequestedInfo>::deserialize(buf)?) } else { None };
        let saved_credentials = if (_flag_flags & (1 << 1)) != 0 { Some(<Vec<crate::enums::PaymentSavedCredentials>>::deserialize(buf)?) } else { None };
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            can_save_credentials,
            password_missing,
            form_id,
            bot_id,
            title,
            description,
            photo,
            invoice,
            provider_id,
            url,
            native_provider,
            native_params,
            additional_methods,
            saved_info,
            saved_credentials,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaymentFormStars {
    pub form_id: i64,
    pub bot_id: i64,
    pub title: String,
    pub description: String,
    pub photo: Option<crate::enums::WebDocument>,
    pub invoice: crate::enums::Invoice,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PaymentFormStars {
    const CONSTRUCTOR_ID: u32 = 0x7bf6b15c;
}
impl crate::Serializable for PaymentFormStars {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.photo.is_some() { _flag_flags |= 1 << 5; }
        (_flag_flags as i32).serialize(buf);
        self.form_id.serialize(buf);
        self.bot_id.serialize(buf);
        self.title.serialize(buf);
        self.description.serialize(buf);
        if let Some(ref v) = self.photo { v.serialize(buf); }
        self.invoice.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PaymentFormStars {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let form_id = <i64>::deserialize(buf)?;
        let bot_id = <i64>::deserialize(buf)?;
        let title = <String>::deserialize(buf)?;
        let description = <String>::deserialize(buf)?;
        let photo = if (_flag_flags & (1 << 5)) != 0 { Some(<crate::enums::WebDocument>::deserialize(buf)?) } else { None };
        let invoice = <crate::enums::Invoice>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            form_id,
            bot_id,
            title,
            description,
            photo,
            invoice,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaymentFormStarGift {
    pub form_id: i64,
    pub invoice: crate::enums::Invoice,
}
impl crate::Identifiable for PaymentFormStarGift {
    const CONSTRUCTOR_ID: u32 = 0xb425cfe1;
}
impl crate::Serializable for PaymentFormStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.form_id.serialize(buf);
        self.invoice.serialize(buf);
    }
}
impl crate::Deserializable for PaymentFormStarGift {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let form_id = <i64>::deserialize(buf)?;
        let invoice = <crate::enums::Invoice>::deserialize(buf)?;
        Ok(Self {
            form_id,
            invoice,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ValidatedRequestedInfo {
    pub id: Option<String>,
    pub shipping_options: Option<Vec<crate::enums::ShippingOption>>,
}
impl crate::Identifiable for ValidatedRequestedInfo {
    const CONSTRUCTOR_ID: u32 = 0xd1451883;
}
impl crate::Serializable for ValidatedRequestedInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.id.is_some() { _flag_flags |= 1 << 0; }
        if self.shipping_options.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.id { v.serialize(buf); }
        if let Some(ref v) = self.shipping_options { v.serialize(buf); }
    }
}
impl crate::Deserializable for ValidatedRequestedInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let id = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let shipping_options = if (_flag_flags & (1 << 1)) != 0 { Some(<Vec<crate::enums::ShippingOption>>::deserialize(buf)?) } else { None };
        Ok(Self {
            id,
            shipping_options,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaymentResult {
    pub updates: crate::enums::Updates,
}
impl crate::Identifiable for PaymentResult {
    const CONSTRUCTOR_ID: u32 = 0x4e5f810d;
}
impl crate::Serializable for PaymentResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.updates.serialize(buf);
    }
}
impl crate::Deserializable for PaymentResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let updates = <crate::enums::Updates>::deserialize(buf)?;
        Ok(Self {
            updates,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaymentVerificationNeeded {
    pub url: String,
}
impl crate::Identifiable for PaymentVerificationNeeded {
    const CONSTRUCTOR_ID: u32 = 0xd8411139;
}
impl crate::Serializable for PaymentVerificationNeeded {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
    }
}
impl crate::Deserializable for PaymentVerificationNeeded {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let url = <String>::deserialize(buf)?;
        Ok(Self {
            url,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaymentReceipt {
    pub date: i32,
    pub bot_id: i64,
    pub provider_id: i64,
    pub title: String,
    pub description: String,
    pub photo: Option<crate::enums::WebDocument>,
    pub invoice: crate::enums::Invoice,
    pub info: Option<crate::enums::PaymentRequestedInfo>,
    pub shipping: Option<crate::enums::ShippingOption>,
    pub tip_amount: Option<i64>,
    pub currency: String,
    pub total_amount: i64,
    pub credentials_title: String,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PaymentReceipt {
    const CONSTRUCTOR_ID: u32 = 0x70c4fe03;
}
impl crate::Serializable for PaymentReceipt {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.photo.is_some() { _flag_flags |= 1 << 2; }
        if self.info.is_some() { _flag_flags |= 1 << 0; }
        if self.shipping.is_some() { _flag_flags |= 1 << 1; }
        if self.tip_amount.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.date.serialize(buf);
        self.bot_id.serialize(buf);
        self.provider_id.serialize(buf);
        self.title.serialize(buf);
        self.description.serialize(buf);
        if let Some(ref v) = self.photo { v.serialize(buf); }
        self.invoice.serialize(buf);
        if let Some(ref v) = self.info { v.serialize(buf); }
        if let Some(ref v) = self.shipping { v.serialize(buf); }
        if let Some(ref v) = self.tip_amount { v.serialize(buf); }
        self.currency.serialize(buf);
        self.total_amount.serialize(buf);
        self.credentials_title.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PaymentReceipt {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let date = <i32>::deserialize(buf)?;
        let bot_id = <i64>::deserialize(buf)?;
        let provider_id = <i64>::deserialize(buf)?;
        let title = <String>::deserialize(buf)?;
        let description = <String>::deserialize(buf)?;
        let photo = if (_flag_flags & (1 << 2)) != 0 { Some(<crate::enums::WebDocument>::deserialize(buf)?) } else { None };
        let invoice = <crate::enums::Invoice>::deserialize(buf)?;
        let info = if (_flag_flags & (1 << 0)) != 0 { Some(<crate::enums::PaymentRequestedInfo>::deserialize(buf)?) } else { None };
        let shipping = if (_flag_flags & (1 << 1)) != 0 { Some(<crate::enums::ShippingOption>::deserialize(buf)?) } else { None };
        let tip_amount = if (_flag_flags & (1 << 3)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let currency = <String>::deserialize(buf)?;
        let total_amount = <i64>::deserialize(buf)?;
        let credentials_title = <String>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            date,
            bot_id,
            provider_id,
            title,
            description,
            photo,
            invoice,
            info,
            shipping,
            tip_amount,
            currency,
            total_amount,
            credentials_title,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaymentReceiptStars {
    pub date: i32,
    pub bot_id: i64,
    pub title: String,
    pub description: String,
    pub photo: Option<crate::enums::WebDocument>,
    pub invoice: crate::enums::Invoice,
    pub currency: String,
    pub total_amount: i64,
    pub transaction_id: String,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PaymentReceiptStars {
    const CONSTRUCTOR_ID: u32 = 0xdabbf83a;
}
impl crate::Serializable for PaymentReceiptStars {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.photo.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.date.serialize(buf);
        self.bot_id.serialize(buf);
        self.title.serialize(buf);
        self.description.serialize(buf);
        if let Some(ref v) = self.photo { v.serialize(buf); }
        self.invoice.serialize(buf);
        self.currency.serialize(buf);
        self.total_amount.serialize(buf);
        self.transaction_id.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PaymentReceiptStars {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let date = <i32>::deserialize(buf)?;
        let bot_id = <i64>::deserialize(buf)?;
        let title = <String>::deserialize(buf)?;
        let description = <String>::deserialize(buf)?;
        let photo = if (_flag_flags & (1 << 2)) != 0 { Some(<crate::enums::WebDocument>::deserialize(buf)?) } else { None };
        let invoice = <crate::enums::Invoice>::deserialize(buf)?;
        let currency = <String>::deserialize(buf)?;
        let total_amount = <i64>::deserialize(buf)?;
        let transaction_id = <String>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            date,
            bot_id,
            title,
            description,
            photo,
            invoice,
            currency,
            total_amount,
            transaction_id,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedInfo {
    pub has_saved_credentials: bool,
    pub saved_info: Option<crate::enums::PaymentRequestedInfo>,
}
impl crate::Identifiable for SavedInfo {
    const CONSTRUCTOR_ID: u32 = 0xfb8fe43c;
}
impl crate::Serializable for SavedInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.has_saved_credentials { _flag_flags |= 1 << 1; }
        if self.saved_info.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.saved_info { v.serialize(buf); }
    }
}
impl crate::Deserializable for SavedInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let has_saved_credentials = (_flag_flags & (1 << 1)) != 0;
        let saved_info = if (_flag_flags & (1 << 0)) != 0 { Some(<crate::enums::PaymentRequestedInfo>::deserialize(buf)?) } else { None };
        Ok(Self {
            has_saved_credentials,
            saved_info,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BankCardData {
    pub title: String,
    pub open_urls: Vec<crate::enums::BankCardOpenUrl>,
}
impl crate::Identifiable for BankCardData {
    const CONSTRUCTOR_ID: u32 = 0x3e24e573;
}
impl crate::Serializable for BankCardData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.title.serialize(buf);
        self.open_urls.serialize(buf);
    }
}
impl crate::Deserializable for BankCardData {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let title = <String>::deserialize(buf)?;
        let open_urls = <Vec<crate::enums::BankCardOpenUrl>>::deserialize(buf)?;
        Ok(Self {
            title,
            open_urls,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportedInvoice {
    pub url: String,
}
impl crate::Identifiable for ExportedInvoice {
    const CONSTRUCTOR_ID: u32 = 0xaed0cbd9;
}
impl crate::Serializable for ExportedInvoice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
    }
}
impl crate::Deserializable for ExportedInvoice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let url = <String>::deserialize(buf)?;
        Ok(Self {
            url,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckedGiftCode {
    pub via_giveaway: bool,
    pub from_id: Option<crate::enums::Peer>,
    pub giveaway_msg_id: Option<i32>,
    pub to_id: Option<i64>,
    pub date: i32,
    pub days: i32,
    pub used_date: Option<i32>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for CheckedGiftCode {
    const CONSTRUCTOR_ID: u32 = 0xeb983f8f;
}
impl crate::Serializable for CheckedGiftCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.via_giveaway { _flag_flags |= 1 << 2; }
        if self.from_id.is_some() { _flag_flags |= 1 << 4; }
        if self.giveaway_msg_id.is_some() { _flag_flags |= 1 << 3; }
        if self.to_id.is_some() { _flag_flags |= 1 << 0; }
        if self.used_date.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.from_id { v.serialize(buf); }
        if let Some(ref v) = self.giveaway_msg_id { v.serialize(buf); }
        if let Some(ref v) = self.to_id { v.serialize(buf); }
        self.date.serialize(buf);
        self.days.serialize(buf);
        if let Some(ref v) = self.used_date { v.serialize(buf); }
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for CheckedGiftCode {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let via_giveaway = (_flag_flags & (1 << 2)) != 0;
        let from_id = if (_flag_flags & (1 << 4)) != 0 { Some(<crate::enums::Peer>::deserialize(buf)?) } else { None };
        let giveaway_msg_id = if (_flag_flags & (1 << 3)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let to_id = if (_flag_flags & (1 << 0)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let date = <i32>::deserialize(buf)?;
        let days = <i32>::deserialize(buf)?;
        let used_date = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            via_giveaway,
            from_id,
            giveaway_msg_id,
            to_id,
            date,
            days,
            used_date,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GiveawayInfo {
    pub participating: bool,
    pub preparing_results: bool,
    pub start_date: i32,
    pub joined_too_early_date: Option<i32>,
    pub admin_disallowed_chat_id: Option<i64>,
    pub disallowed_country: Option<String>,
}
impl crate::Identifiable for GiveawayInfo {
    const CONSTRUCTOR_ID: u32 = 0x4367daa0;
}
impl crate::Serializable for GiveawayInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.participating { _flag_flags |= 1 << 0; }
        if self.preparing_results { _flag_flags |= 1 << 3; }
        if self.joined_too_early_date.is_some() { _flag_flags |= 1 << 1; }
        if self.admin_disallowed_chat_id.is_some() { _flag_flags |= 1 << 2; }
        if self.disallowed_country.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        self.start_date.serialize(buf);
        if let Some(ref v) = self.joined_too_early_date { v.serialize(buf); }
        if let Some(ref v) = self.admin_disallowed_chat_id { v.serialize(buf); }
        if let Some(ref v) = self.disallowed_country { v.serialize(buf); }
    }
}
impl crate::Deserializable for GiveawayInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let participating = (_flag_flags & (1 << 0)) != 0;
        let preparing_results = (_flag_flags & (1 << 3)) != 0;
        let start_date = <i32>::deserialize(buf)?;
        let joined_too_early_date = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let admin_disallowed_chat_id = if (_flag_flags & (1 << 2)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let disallowed_country = if (_flag_flags & (1 << 4)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            participating,
            preparing_results,
            start_date,
            joined_too_early_date,
            admin_disallowed_chat_id,
            disallowed_country,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GiveawayInfoResults {
    pub winner: bool,
    pub refunded: bool,
    pub start_date: i32,
    pub gift_code_slug: Option<String>,
    pub stars_prize: Option<i64>,
    pub finish_date: i32,
    pub winners_count: i32,
    pub activated_count: Option<i32>,
}
impl crate::Identifiable for GiveawayInfoResults {
    const CONSTRUCTOR_ID: u32 = 0xe175e66f;
}
impl crate::Serializable for GiveawayInfoResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.winner { _flag_flags |= 1 << 0; }
        if self.refunded { _flag_flags |= 1 << 1; }
        if self.gift_code_slug.is_some() { _flag_flags |= 1 << 3; }
        if self.stars_prize.is_some() { _flag_flags |= 1 << 4; }
        if self.activated_count.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.start_date.serialize(buf);
        if let Some(ref v) = self.gift_code_slug { v.serialize(buf); }
        if let Some(ref v) = self.stars_prize { v.serialize(buf); }
        self.finish_date.serialize(buf);
        self.winners_count.serialize(buf);
        if let Some(ref v) = self.activated_count { v.serialize(buf); }
    }
}
impl crate::Deserializable for GiveawayInfoResults {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let winner = (_flag_flags & (1 << 0)) != 0;
        let refunded = (_flag_flags & (1 << 1)) != 0;
        let start_date = <i32>::deserialize(buf)?;
        let gift_code_slug = if (_flag_flags & (1 << 3)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let stars_prize = if (_flag_flags & (1 << 4)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let finish_date = <i32>::deserialize(buf)?;
        let winners_count = <i32>::deserialize(buf)?;
        let activated_count = if (_flag_flags & (1 << 2)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        Ok(Self {
            winner,
            refunded,
            start_date,
            gift_code_slug,
            stars_prize,
            finish_date,
            winners_count,
            activated_count,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarsStatus {
    pub balance: crate::enums::StarsAmount,
    pub subscriptions: Option<Vec<crate::enums::StarsSubscription>>,
    pub subscriptions_next_offset: Option<String>,
    pub subscriptions_missing_balance: Option<i64>,
    pub history: Option<Vec<crate::enums::StarsTransaction>>,
    pub next_offset: Option<String>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for StarsStatus {
    const CONSTRUCTOR_ID: u32 = 0x6c9ce8ed;
}
impl crate::Serializable for StarsStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.subscriptions.is_some() { _flag_flags |= 1 << 1; }
        if self.subscriptions_next_offset.is_some() { _flag_flags |= 1 << 2; }
        if self.subscriptions_missing_balance.is_some() { _flag_flags |= 1 << 4; }
        if self.history.is_some() { _flag_flags |= 1 << 3; }
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.balance.serialize(buf);
        if let Some(ref v) = self.subscriptions { v.serialize(buf); }
        if let Some(ref v) = self.subscriptions_next_offset { v.serialize(buf); }
        if let Some(ref v) = self.subscriptions_missing_balance { v.serialize(buf); }
        if let Some(ref v) = self.history { v.serialize(buf); }
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for StarsStatus {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let balance = <crate::enums::StarsAmount>::deserialize(buf)?;
        let subscriptions = if (_flag_flags & (1 << 1)) != 0 { Some(<Vec<crate::enums::StarsSubscription>>::deserialize(buf)?) } else { None };
        let subscriptions_next_offset = if (_flag_flags & (1 << 2)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let subscriptions_missing_balance = if (_flag_flags & (1 << 4)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let history = if (_flag_flags & (1 << 3)) != 0 { Some(<Vec<crate::enums::StarsTransaction>>::deserialize(buf)?) } else { None };
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            balance,
            subscriptions,
            subscriptions_next_offset,
            subscriptions_missing_balance,
            history,
            next_offset,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarsRevenueStats {
    pub top_hours_graph: Option<crate::enums::StatsGraph>,
    pub revenue_graph: crate::enums::StatsGraph,
    pub status: crate::enums::StarsRevenueStatus,
    pub usd_rate: f64,
}
impl crate::Identifiable for StarsRevenueStats {
    const CONSTRUCTOR_ID: u32 = 0x6c207376;
}
impl crate::Serializable for StarsRevenueStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.top_hours_graph.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.top_hours_graph { v.serialize(buf); }
        self.revenue_graph.serialize(buf);
        self.status.serialize(buf);
        self.usd_rate.serialize(buf);
    }
}
impl crate::Deserializable for StarsRevenueStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let top_hours_graph = if (_flag_flags & (1 << 0)) != 0 { Some(<crate::enums::StatsGraph>::deserialize(buf)?) } else { None };
        let revenue_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let status = <crate::enums::StarsRevenueStatus>::deserialize(buf)?;
        let usd_rate = <f64>::deserialize(buf)?;
        Ok(Self {
            top_hours_graph,
            revenue_graph,
            status,
            usd_rate,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarsRevenueWithdrawalUrl {
    pub url: String,
}
impl crate::Identifiable for StarsRevenueWithdrawalUrl {
    const CONSTRUCTOR_ID: u32 = 0x1dab80b7;
}
impl crate::Serializable for StarsRevenueWithdrawalUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
    }
}
impl crate::Deserializable for StarsRevenueWithdrawalUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let url = <String>::deserialize(buf)?;
        Ok(Self {
            url,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarsRevenueAdsAccountUrl {
    pub url: String,
}
impl crate::Identifiable for StarsRevenueAdsAccountUrl {
    const CONSTRUCTOR_ID: u32 = 0x394e7f21;
}
impl crate::Serializable for StarsRevenueAdsAccountUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
    }
}
impl crate::Deserializable for StarsRevenueAdsAccountUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let url = <String>::deserialize(buf)?;
        Ok(Self {
            url,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftsNotModified {}
impl crate::Identifiable for StarGiftsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xa388a368;
}
impl crate::Serializable for StarGiftsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGifts {
    pub hash: i32,
    pub gifts: Vec<crate::enums::StarGift>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for StarGifts {
    const CONSTRUCTOR_ID: u32 = 0x2ed82995;
}
impl crate::Serializable for StarGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.gifts.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for StarGifts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i32>::deserialize(buf)?;
        let gifts = <Vec<crate::enums::StarGift>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            hash,
            gifts,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConnectedStarRefBots {
    pub count: i32,
    pub connected_bots: Vec<crate::enums::ConnectedBotStarRef>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ConnectedStarRefBots {
    const CONSTRUCTOR_ID: u32 = 0x98d5ea1d;
}
impl crate::Serializable for ConnectedStarRefBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.connected_bots.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ConnectedStarRefBots {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let connected_bots = <Vec<crate::enums::ConnectedBotStarRef>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            connected_bots,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SuggestedStarRefBots {
    pub count: i32,
    pub suggested_bots: Vec<crate::enums::StarRefProgram>,
    pub users: Vec<crate::enums::User>,
    pub next_offset: Option<String>,
}
impl crate::Identifiable for SuggestedStarRefBots {
    const CONSTRUCTOR_ID: u32 = 0xb4d5d859;
}
impl crate::Serializable for SuggestedStarRefBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.suggested_bots.serialize(buf);
        self.users.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
    }
}
impl crate::Deserializable for SuggestedStarRefBots {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let suggested_bots = <Vec<crate::enums::StarRefProgram>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            count,
            suggested_bots,
            users,
            next_offset,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftUpgradePreview {
    pub sample_attributes: Vec<crate::enums::StarGiftAttribute>,
    pub prices: Vec<crate::enums::StarGiftUpgradePrice>,
    pub next_prices: Vec<crate::enums::StarGiftUpgradePrice>,
}
impl crate::Identifiable for StarGiftUpgradePreview {
    const CONSTRUCTOR_ID: u32 = 0x3de1dfed;
}
impl crate::Serializable for StarGiftUpgradePreview {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.sample_attributes.serialize(buf);
        self.prices.serialize(buf);
        self.next_prices.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftUpgradePreview {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let sample_attributes = <Vec<crate::enums::StarGiftAttribute>>::deserialize(buf)?;
        let prices = <Vec<crate::enums::StarGiftUpgradePrice>>::deserialize(buf)?;
        let next_prices = <Vec<crate::enums::StarGiftUpgradePrice>>::deserialize(buf)?;
        Ok(Self {
            sample_attributes,
            prices,
            next_prices,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UniqueStarGift {
    pub gift: crate::enums::StarGift,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for UniqueStarGift {
    const CONSTRUCTOR_ID: u32 = 0x416c56e8;
}
impl crate::Serializable for UniqueStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.gift.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for UniqueStarGift {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let gift = <crate::enums::StarGift>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            gift,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedStarGifts {
    pub count: i32,
    pub chat_notifications_enabled: Option<bool>,
    pub gifts: Vec<crate::enums::SavedStarGift>,
    pub next_offset: Option<String>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for SavedStarGifts {
    const CONSTRUCTOR_ID: u32 = 0x95f389b1;
}
impl crate::Serializable for SavedStarGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.chat_notifications_enabled.is_some() { _flag_flags |= 1 << 1; }
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        if let Some(ref v) = self.chat_notifications_enabled { v.serialize(buf); }
        self.gifts.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for SavedStarGifts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let chat_notifications_enabled = if (_flag_flags & (1 << 1)) != 0 { Some(<bool>::deserialize(buf)?) } else { None };
        let gifts = <Vec<crate::enums::SavedStarGift>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            chat_notifications_enabled,
            gifts,
            next_offset,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftWithdrawalUrl {
    pub url: String,
}
impl crate::Identifiable for StarGiftWithdrawalUrl {
    const CONSTRUCTOR_ID: u32 = 0x84aa3a9c;
}
impl crate::Serializable for StarGiftWithdrawalUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftWithdrawalUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let url = <String>::deserialize(buf)?;
        Ok(Self {
            url,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResaleStarGifts {
    pub count: i32,
    pub gifts: Vec<crate::enums::StarGift>,
    pub next_offset: Option<String>,
    pub attributes: Option<Vec<crate::enums::StarGiftAttribute>>,
    pub attributes_hash: Option<i64>,
    pub chats: Vec<crate::enums::Chat>,
    pub counters: Option<Vec<crate::enums::StarGiftAttributeCounter>>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ResaleStarGifts {
    const CONSTRUCTOR_ID: u32 = 0x947a12df;
}
impl crate::Serializable for ResaleStarGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        if self.attributes.is_some() { _flag_flags |= 1 << 1; }
        if self.attributes_hash.is_some() { _flag_flags |= 1 << 1; }
        if self.counters.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.gifts.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        if let Some(ref v) = self.attributes { v.serialize(buf); }
        if let Some(ref v) = self.attributes_hash { v.serialize(buf); }
        self.chats.serialize(buf);
        if let Some(ref v) = self.counters { v.serialize(buf); }
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ResaleStarGifts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let gifts = <Vec<crate::enums::StarGift>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let attributes = if (_flag_flags & (1 << 1)) != 0 { Some(<Vec<crate::enums::StarGiftAttribute>>::deserialize(buf)?) } else { None };
        let attributes_hash = if (_flag_flags & (1 << 1)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let counters = if (_flag_flags & (1 << 2)) != 0 { Some(<Vec<crate::enums::StarGiftAttributeCounter>>::deserialize(buf)?) } else { None };
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            gifts,
            next_offset,
            attributes,
            attributes_hash,
            chats,
            counters,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftCollectionsNotModified {}
impl crate::Identifiable for StarGiftCollectionsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xa0ba4f17;
}
impl crate::Serializable for StarGiftCollectionsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftCollectionsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftCollections {
    pub collections: Vec<crate::enums::StarGiftCollection>,
}
impl crate::Identifiable for StarGiftCollections {
    const CONSTRUCTOR_ID: u32 = 0x8a2932f3;
}
impl crate::Serializable for StarGiftCollections {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.collections.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftCollections {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let collections = <Vec<crate::enums::StarGiftCollection>>::deserialize(buf)?;
        Ok(Self {
            collections,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UniqueStarGiftValueInfo {
    pub last_sale_on_fragment: bool,
    pub value_is_average: bool,
    pub currency: String,
    pub value: i64,
    pub initial_sale_date: i32,
    pub initial_sale_stars: i64,
    pub initial_sale_price: i64,
    pub last_sale_date: Option<i32>,
    pub last_sale_price: Option<i64>,
    pub floor_price: Option<i64>,
    pub average_price: Option<i64>,
    pub listed_count: Option<i32>,
    pub fragment_listed_count: Option<i32>,
    pub fragment_listed_url: Option<String>,
}
impl crate::Identifiable for UniqueStarGiftValueInfo {
    const CONSTRUCTOR_ID: u32 = 0x512fe446;
}
impl crate::Serializable for UniqueStarGiftValueInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.last_sale_on_fragment { _flag_flags |= 1 << 1; }
        if self.value_is_average { _flag_flags |= 1 << 6; }
        if self.last_sale_date.is_some() { _flag_flags |= 1 << 0; }
        if self.last_sale_price.is_some() { _flag_flags |= 1 << 0; }
        if self.floor_price.is_some() { _flag_flags |= 1 << 2; }
        if self.average_price.is_some() { _flag_flags |= 1 << 3; }
        if self.listed_count.is_some() { _flag_flags |= 1 << 4; }
        if self.fragment_listed_count.is_some() { _flag_flags |= 1 << 5; }
        if self.fragment_listed_url.is_some() { _flag_flags |= 1 << 5; }
        (_flag_flags as i32).serialize(buf);
        self.currency.serialize(buf);
        self.value.serialize(buf);
        self.initial_sale_date.serialize(buf);
        self.initial_sale_stars.serialize(buf);
        self.initial_sale_price.serialize(buf);
        if let Some(ref v) = self.last_sale_date { v.serialize(buf); }
        if let Some(ref v) = self.last_sale_price { v.serialize(buf); }
        if let Some(ref v) = self.floor_price { v.serialize(buf); }
        if let Some(ref v) = self.average_price { v.serialize(buf); }
        if let Some(ref v) = self.listed_count { v.serialize(buf); }
        if let Some(ref v) = self.fragment_listed_count { v.serialize(buf); }
        if let Some(ref v) = self.fragment_listed_url { v.serialize(buf); }
    }
}
impl crate::Deserializable for UniqueStarGiftValueInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let last_sale_on_fragment = (_flag_flags & (1 << 1)) != 0;
        let value_is_average = (_flag_flags & (1 << 6)) != 0;
        let currency = <String>::deserialize(buf)?;
        let value = <i64>::deserialize(buf)?;
        let initial_sale_date = <i32>::deserialize(buf)?;
        let initial_sale_stars = <i64>::deserialize(buf)?;
        let initial_sale_price = <i64>::deserialize(buf)?;
        let last_sale_date = if (_flag_flags & (1 << 0)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let last_sale_price = if (_flag_flags & (1 << 0)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let floor_price = if (_flag_flags & (1 << 2)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let average_price = if (_flag_flags & (1 << 3)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let listed_count = if (_flag_flags & (1 << 4)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let fragment_listed_count = if (_flag_flags & (1 << 5)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let fragment_listed_url = if (_flag_flags & (1 << 5)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            last_sale_on_fragment,
            value_is_average,
            currency,
            value,
            initial_sale_date,
            initial_sale_stars,
            initial_sale_price,
            last_sale_date,
            last_sale_price,
            floor_price,
            average_price,
            listed_count,
            fragment_listed_count,
            fragment_listed_url,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckCanSendGiftResultOk {}
impl crate::Identifiable for CheckCanSendGiftResultOk {
    const CONSTRUCTOR_ID: u32 = 0x374fa7ad;
}
impl crate::Serializable for CheckCanSendGiftResultOk {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for CheckCanSendGiftResultOk {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckCanSendGiftResultFail {
    pub reason: crate::enums::TextWithEntities,
}
impl crate::Identifiable for CheckCanSendGiftResultFail {
    const CONSTRUCTOR_ID: u32 = 0xd5e58274;
}
impl crate::Serializable for CheckCanSendGiftResultFail {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.reason.serialize(buf);
    }
}
impl crate::Deserializable for CheckCanSendGiftResultFail {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let reason = <crate::enums::TextWithEntities>::deserialize(buf)?;
        Ok(Self {
            reason,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftAuctionState {
    pub gift: crate::enums::StarGift,
    pub state: crate::enums::StarGiftAuctionState,
    pub user_state: crate::enums::StarGiftAuctionUserState,
    pub timeout: i32,
    pub users: Vec<crate::enums::User>,
    pub chats: Vec<crate::enums::Chat>,
}
impl crate::Identifiable for StarGiftAuctionState {
    const CONSTRUCTOR_ID: u32 = 0x6b39f4ec;
}
impl crate::Serializable for StarGiftAuctionState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.gift.serialize(buf);
        self.state.serialize(buf);
        self.user_state.serialize(buf);
        self.timeout.serialize(buf);
        self.users.serialize(buf);
        self.chats.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftAuctionState {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let gift = <crate::enums::StarGift>::deserialize(buf)?;
        let state = <crate::enums::StarGiftAuctionState>::deserialize(buf)?;
        let user_state = <crate::enums::StarGiftAuctionUserState>::deserialize(buf)?;
        let timeout = <i32>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        Ok(Self {
            gift,
            state,
            user_state,
            timeout,
            users,
            chats,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftAuctionAcquiredGifts {
    pub gifts: Vec<crate::enums::StarGiftAuctionAcquiredGift>,
    pub users: Vec<crate::enums::User>,
    pub chats: Vec<crate::enums::Chat>,
}
impl crate::Identifiable for StarGiftAuctionAcquiredGifts {
    const CONSTRUCTOR_ID: u32 = 0x7d5bd1f0;
}
impl crate::Serializable for StarGiftAuctionAcquiredGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.gifts.serialize(buf);
        self.users.serialize(buf);
        self.chats.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftAuctionAcquiredGifts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let gifts = <Vec<crate::enums::StarGiftAuctionAcquiredGift>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        Ok(Self {
            gifts,
            users,
            chats,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftActiveAuctionsNotModified {}
impl crate::Identifiable for StarGiftActiveAuctionsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xdb33dad0;
}
impl crate::Serializable for StarGiftActiveAuctionsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftActiveAuctionsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftActiveAuctions {
    pub auctions: Vec<crate::enums::StarGiftActiveAuctionState>,
    pub users: Vec<crate::enums::User>,
    pub chats: Vec<crate::enums::Chat>,
}
impl crate::Identifiable for StarGiftActiveAuctions {
    const CONSTRUCTOR_ID: u32 = 0xaef6abbc;
}
impl crate::Serializable for StarGiftActiveAuctions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.auctions.serialize(buf);
        self.users.serialize(buf);
        self.chats.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftActiveAuctions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let auctions = <Vec<crate::enums::StarGiftActiveAuctionState>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        Ok(Self {
            auctions,
            users,
            chats,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftUpgradeAttributes {
    pub attributes: Vec<crate::enums::StarGiftAttribute>,
}
impl crate::Identifiable for StarGiftUpgradeAttributes {
    const CONSTRUCTOR_ID: u32 = 0x46c6e36f;
}
impl crate::Serializable for StarGiftUpgradeAttributes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.attributes.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftUpgradeAttributes {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let attributes = <Vec<crate::enums::StarGiftAttribute>>::deserialize(buf)?;
        Ok(Self {
            attributes,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurrencyRates {
    pub rates: Vec<crate::enums::CurrencyRate>,
}
impl crate::Identifiable for CurrencyRates {
    const CONSTRUCTOR_ID: u32 = 0xbbcce4c2;
}
impl crate::Serializable for CurrencyRates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.rates.serialize(buf);
    }
}
impl crate::Deserializable for CurrencyRates {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let rates = <Vec<crate::enums::CurrencyRate>>::deserialize(buf)?;
        Ok(Self {
            rates,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftDepositPayload {
    pub nft_address: String,
    pub payload: Vec<u8>,
    pub amount: i64,
}
impl crate::Identifiable for StarGiftDepositPayload {
    const CONSTRUCTOR_ID: u32 = 0x725bb4eb;
}
impl crate::Serializable for StarGiftDepositPayload {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.nft_address.serialize(buf);
        self.payload.serialize(buf);
        self.amount.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftDepositPayload {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let nft_address = <String>::deserialize(buf)?;
        let payload = <Vec<u8>>::deserialize(buf)?;
        let amount = <i64>::deserialize(buf)?;
        Ok(Self {
            nft_address,
            payload,
            amount,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftOnchainSalePayload {
    pub gasless_available: bool,
    pub nft_address: String,
    pub amount: i64,
    pub payload: Vec<u8>,
}
impl crate::Identifiable for StarGiftOnchainSalePayload {
    const CONSTRUCTOR_ID: u32 = 0x3d1356f0;
}
impl crate::Serializable for StarGiftOnchainSalePayload {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.gasless_available { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.nft_address.serialize(buf);
        self.amount.serialize(buf);
        self.payload.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftOnchainSalePayload {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let gasless_available = (_flag_flags & (1 << 0)) != 0;
        let nft_address = <String>::deserialize(buf)?;
        let amount = <i64>::deserialize(buf)?;
        let payload = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            gasless_available,
            nft_address,
            amount,
            payload,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftOnchainFixedSalePayload {
    pub sale_address: String,
    pub messages: Vec<crate::enums::payments::StarGiftOnchainOfferTxMessage>,
    pub gasless_messages: Option<Vec<crate::enums::payments::StarGiftOnchainOfferTxMessage>>,
}
impl crate::Identifiable for StarGiftOnchainFixedSalePayload {
    const CONSTRUCTOR_ID: u32 = 0x82f9c2b7;
}
impl crate::Serializable for StarGiftOnchainFixedSalePayload {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.gasless_messages.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.sale_address.serialize(buf);
        self.messages.serialize(buf);
        if let Some(ref v) = self.gasless_messages { v.serialize(buf); }
    }
}
impl crate::Deserializable for StarGiftOnchainFixedSalePayload {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let sale_address = <String>::deserialize(buf)?;
        let messages = <Vec<crate::enums::payments::StarGiftOnchainOfferTxMessage>>::deserialize(buf)?;
        let gasless_messages = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<crate::enums::payments::StarGiftOnchainOfferTxMessage>>::deserialize(buf)?) } else { None };
        Ok(Self {
            sale_address,
            messages,
            gasless_messages,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftOnchainOfferTxInitState {
    pub code: Vec<u8>,
    pub data: Vec<u8>,
}
impl crate::Identifiable for StarGiftOnchainOfferTxInitState {
    const CONSTRUCTOR_ID: u32 = 0x08d6e475;
}
impl crate::Serializable for StarGiftOnchainOfferTxInitState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.code.serialize(buf);
        self.data.serialize(buf);
    }
}
impl crate::Deserializable for StarGiftOnchainOfferTxInitState {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let code = <Vec<u8>>::deserialize(buf)?;
        let data = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            code,
            data,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftOnchainOfferTxMessage {
    pub destination: String,
    pub value: i64,
    pub mode: i32,
    pub body: Vec<u8>,
    pub init_state: Option<crate::enums::payments::StarGiftOnchainOfferTxInitState>,
}
impl crate::Identifiable for StarGiftOnchainOfferTxMessage {
    const CONSTRUCTOR_ID: u32 = 0x889c8615;
}
impl crate::Serializable for StarGiftOnchainOfferTxMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.init_state.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.destination.serialize(buf);
        self.value.serialize(buf);
        self.mode.serialize(buf);
        self.body.serialize(buf);
        if let Some(ref v) = self.init_state { v.serialize(buf); }
    }
}
impl crate::Deserializable for StarGiftOnchainOfferTxMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let destination = <String>::deserialize(buf)?;
        let value = <i64>::deserialize(buf)?;
        let mode = <i32>::deserialize(buf)?;
        let body = <Vec<u8>>::deserialize(buf)?;
        let init_state = if (_flag_flags & (1 << 0)) != 0 { Some(<crate::enums::payments::StarGiftOnchainOfferTxInitState>::deserialize(buf)?) } else { None };
        Ok(Self {
            destination,
            value,
            mode,
            body,
            init_state,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarGiftOnchainOfferTx {
    pub offer_id: i64,
    pub offer_address: String,
    pub expires_at: i32,
    pub message: crate::enums::payments::StarGiftOnchainOfferTxMessage,
    pub gasless_message: Option<crate::enums::payments::StarGiftOnchainOfferTxMessage>,
    pub rent_budget: Option<i64>,
    pub execution_allowance: Option<i64>,
    pub forward_amount: Option<i64>,
    pub fine: Option<i64>,
}
impl crate::Identifiable for StarGiftOnchainOfferTx {
    const CONSTRUCTOR_ID: u32 = 0xfe5681cf;
}
impl crate::Serializable for StarGiftOnchainOfferTx {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.gasless_message.is_some() { _flag_flags |= 1 << 3; }
        if self.rent_budget.is_some() { _flag_flags |= 1 << 0; }
        if self.execution_allowance.is_some() { _flag_flags |= 1 << 0; }
        if self.forward_amount.is_some() { _flag_flags |= 1 << 1; }
        if self.fine.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.offer_id.serialize(buf);
        self.offer_address.serialize(buf);
        self.expires_at.serialize(buf);
        self.message.serialize(buf);
        if let Some(ref v) = self.gasless_message { v.serialize(buf); }
        if let Some(ref v) = self.rent_budget { v.serialize(buf); }
        if let Some(ref v) = self.execution_allowance { v.serialize(buf); }
        if let Some(ref v) = self.forward_amount { v.serialize(buf); }
        if let Some(ref v) = self.fine { v.serialize(buf); }
    }
}
impl crate::Deserializable for StarGiftOnchainOfferTx {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let offer_id = <i64>::deserialize(buf)?;
        let offer_address = <String>::deserialize(buf)?;
        let expires_at = <i32>::deserialize(buf)?;
        let message = <crate::enums::payments::StarGiftOnchainOfferTxMessage>::deserialize(buf)?;
        let gasless_message = if (_flag_flags & (1 << 3)) != 0 { Some(<crate::enums::payments::StarGiftOnchainOfferTxMessage>::deserialize(buf)?) } else { None };
        let rent_budget = if (_flag_flags & (1 << 0)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let execution_allowance = if (_flag_flags & (1 << 0)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let forward_amount = if (_flag_flags & (1 << 1)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let fine = if (_flag_flags & (1 << 2)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        Ok(Self {
            offer_id,
            offer_address,
            expires_at,
            message,
            gasless_message,
            rent_budget,
            execution_allowance,
            forward_amount,
            fine,
        })
    }
}

