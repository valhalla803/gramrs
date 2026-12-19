#[derive(Clone, Debug, PartialEq)]
pub struct GetPaymentForm {
    pub invoice: crate::enums::InputInvoice,
    pub theme_params: Option<crate::enums::DataJSON>,
}
impl crate::Identifiable for GetPaymentForm {
    const CONSTRUCTOR_ID: u32 = 0x37148dbb;
}
impl crate::Serializable for GetPaymentForm {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.theme_params.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.invoice.serialize(buf);
        if let Some(ref v) = self.theme_params { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetPaymentForm {
    type Return = crate::enums::payments::PaymentForm;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPaymentReceipt {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
}
impl crate::Identifiable for GetPaymentReceipt {
    const CONSTRUCTOR_ID: u32 = 0x2478d1cc;
}
impl crate::Serializable for GetPaymentReceipt {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetPaymentReceipt {
    type Return = crate::enums::payments::PaymentReceipt;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ValidateRequestedInfo {
    pub save: bool,
    pub invoice: crate::enums::InputInvoice,
    pub info: crate::enums::PaymentRequestedInfo,
}
impl crate::Identifiable for ValidateRequestedInfo {
    const CONSTRUCTOR_ID: u32 = 0xb6c8f12b;
}
impl crate::Serializable for ValidateRequestedInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.save { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.invoice.serialize(buf);
        self.info.serialize(buf);
    }
}
impl crate::RemoteCall for ValidateRequestedInfo {
    type Return = crate::enums::payments::ValidatedRequestedInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendPaymentForm {
    pub form_id: i64,
    pub invoice: crate::enums::InputInvoice,
    pub requested_info_id: Option<String>,
    pub shipping_option_id: Option<String>,
    pub credentials: crate::enums::InputPaymentCredentials,
    pub tip_amount: Option<i64>,
}
impl crate::Identifiable for SendPaymentForm {
    const CONSTRUCTOR_ID: u32 = 0x2d03522f;
}
impl crate::Serializable for SendPaymentForm {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.requested_info_id.is_some() { _flag_flags |= 1 << 0; }
        if self.shipping_option_id.is_some() { _flag_flags |= 1 << 1; }
        if self.tip_amount.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.form_id.serialize(buf);
        self.invoice.serialize(buf);
        if let Some(ref v) = self.requested_info_id { v.serialize(buf); }
        if let Some(ref v) = self.shipping_option_id { v.serialize(buf); }
        self.credentials.serialize(buf);
        if let Some(ref v) = self.tip_amount { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendPaymentForm {
    type Return = crate::enums::payments::PaymentResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedInfo {}
impl crate::Identifiable for GetSavedInfo {
    const CONSTRUCTOR_ID: u32 = 0x227d824b;
}
impl crate::Serializable for GetSavedInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedInfo {
    type Return = crate::enums::payments::SavedInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClearSavedInfo {
    pub credentials: bool,
    pub info: bool,
}
impl crate::Identifiable for ClearSavedInfo {
    const CONSTRUCTOR_ID: u32 = 0xd83d70c1;
}
impl crate::Serializable for ClearSavedInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.credentials { _flag_flags |= 1 << 0; }
        if self.info { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for ClearSavedInfo {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBankCardData {
    pub number: String,
}
impl crate::Identifiable for GetBankCardData {
    const CONSTRUCTOR_ID: u32 = 0x2e79d779;
}
impl crate::Serializable for GetBankCardData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.number.serialize(buf);
    }
}
impl crate::RemoteCall for GetBankCardData {
    type Return = crate::enums::payments::BankCardData;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportInvoice {
    pub invoice_media: crate::enums::InputMedia,
}
impl crate::Identifiable for ExportInvoice {
    const CONSTRUCTOR_ID: u32 = 0x0f91b065;
}
impl crate::Serializable for ExportInvoice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.invoice_media.serialize(buf);
    }
}
impl crate::RemoteCall for ExportInvoice {
    type Return = crate::enums::payments::ExportedInvoice;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AssignAppStoreTransaction {
    pub receipt: Vec<u8>,
    pub purpose: crate::enums::InputStorePaymentPurpose,
}
impl crate::Identifiable for AssignAppStoreTransaction {
    const CONSTRUCTOR_ID: u32 = 0x80ed747d;
}
impl crate::Serializable for AssignAppStoreTransaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.receipt.serialize(buf);
        self.purpose.serialize(buf);
    }
}
impl crate::RemoteCall for AssignAppStoreTransaction {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AssignPlayMarketTransaction {
    pub receipt: crate::enums::DataJSON,
    pub purpose: crate::enums::InputStorePaymentPurpose,
}
impl crate::Identifiable for AssignPlayMarketTransaction {
    const CONSTRUCTOR_ID: u32 = 0xdffd50d3;
}
impl crate::Serializable for AssignPlayMarketTransaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.receipt.serialize(buf);
        self.purpose.serialize(buf);
    }
}
impl crate::RemoteCall for AssignPlayMarketTransaction {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPremiumGiftCodeOptions {
    pub boost_peer: Option<crate::enums::InputPeer>,
}
impl crate::Identifiable for GetPremiumGiftCodeOptions {
    const CONSTRUCTOR_ID: u32 = 0x2757ba54;
}
impl crate::Serializable for GetPremiumGiftCodeOptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.boost_peer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.boost_peer { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetPremiumGiftCodeOptions {
    type Return = Vec<crate::enums::PremiumGiftCodeOption>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckGiftCode {
    pub slug: String,
}
impl crate::Identifiable for CheckGiftCode {
    const CONSTRUCTOR_ID: u32 = 0x8e51b4c1;
}
impl crate::Serializable for CheckGiftCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for CheckGiftCode {
    type Return = crate::enums::payments::CheckedGiftCode;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ApplyGiftCode {
    pub slug: String,
}
impl crate::Identifiable for ApplyGiftCode {
    const CONSTRUCTOR_ID: u32 = 0xf6e26854;
}
impl crate::Serializable for ApplyGiftCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for ApplyGiftCode {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGiveawayInfo {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
}
impl crate::Identifiable for GetGiveawayInfo {
    const CONSTRUCTOR_ID: u32 = 0xf4239425;
}
impl crate::Serializable for GetGiveawayInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetGiveawayInfo {
    type Return = crate::enums::payments::GiveawayInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct LaunchPrepaidGiveaway {
    pub peer: crate::enums::InputPeer,
    pub giveaway_id: i64,
    pub purpose: crate::enums::InputStorePaymentPurpose,
}
impl crate::Identifiable for LaunchPrepaidGiveaway {
    const CONSTRUCTOR_ID: u32 = 0x5ff58f20;
}
impl crate::Serializable for LaunchPrepaidGiveaway {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.giveaway_id.serialize(buf);
        self.purpose.serialize(buf);
    }
}
impl crate::RemoteCall for LaunchPrepaidGiveaway {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarsTopupOptions {}
impl crate::Identifiable for GetStarsTopupOptions {
    const CONSTRUCTOR_ID: u32 = 0xc00ec7d3;
}
impl crate::Serializable for GetStarsTopupOptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarsTopupOptions {
    type Return = Vec<crate::enums::StarsTopupOption>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarsStatus {
    pub ton: bool,
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetStarsStatus {
    const CONSTRUCTOR_ID: u32 = 0x4ea9b3bf;
}
impl crate::Serializable for GetStarsStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.ton { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarsStatus {
    type Return = crate::enums::payments::StarsStatus;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarsTransactions {
    pub inbound: bool,
    pub outbound: bool,
    pub ascending: bool,
    pub ton: bool,
    pub subscription_id: Option<String>,
    pub peer: crate::enums::InputPeer,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetStarsTransactions {
    const CONSTRUCTOR_ID: u32 = 0x69da4557;
}
impl crate::Serializable for GetStarsTransactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.inbound { _flag_flags |= 1 << 0; }
        if self.outbound { _flag_flags |= 1 << 1; }
        if self.ascending { _flag_flags |= 1 << 2; }
        if self.ton { _flag_flags |= 1 << 4; }
        if self.subscription_id.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.subscription_id { v.serialize(buf); }
        self.peer.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarsTransactions {
    type Return = crate::enums::payments::StarsStatus;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendStarsForm {
    pub form_id: i64,
    pub invoice: crate::enums::InputInvoice,
}
impl crate::Identifiable for SendStarsForm {
    const CONSTRUCTOR_ID: u32 = 0x7998c914;
}
impl crate::Serializable for SendStarsForm {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.form_id.serialize(buf);
        self.invoice.serialize(buf);
    }
}
impl crate::RemoteCall for SendStarsForm {
    type Return = crate::enums::payments::PaymentResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RefundStarsCharge {
    pub user_id: crate::enums::InputUser,
    pub charge_id: String,
}
impl crate::Identifiable for RefundStarsCharge {
    const CONSTRUCTOR_ID: u32 = 0x25ae8f4a;
}
impl crate::Serializable for RefundStarsCharge {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.charge_id.serialize(buf);
    }
}
impl crate::RemoteCall for RefundStarsCharge {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarsRevenueStats {
    pub dark: bool,
    pub ton: bool,
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetStarsRevenueStats {
    const CONSTRUCTOR_ID: u32 = 0xd91ffad6;
}
impl crate::Serializable for GetStarsRevenueStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.dark { _flag_flags |= 1 << 0; }
        if self.ton { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarsRevenueStats {
    type Return = crate::enums::payments::StarsRevenueStats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarsRevenueWithdrawalUrl {
    pub ton: bool,
    pub peer: crate::enums::InputPeer,
    pub amount: Option<i64>,
    pub password: crate::enums::InputCheckPasswordSRP,
}
impl crate::Identifiable for GetStarsRevenueWithdrawalUrl {
    const CONSTRUCTOR_ID: u32 = 0x2433dc92;
}
impl crate::Serializable for GetStarsRevenueWithdrawalUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.ton { _flag_flags |= 1 << 0; }
        if self.amount.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.amount { v.serialize(buf); }
        self.password.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarsRevenueWithdrawalUrl {
    type Return = crate::enums::payments::StarsRevenueWithdrawalUrl;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarsRevenueAdsAccountUrl {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetStarsRevenueAdsAccountUrl {
    const CONSTRUCTOR_ID: u32 = 0xd1d7efc5;
}
impl crate::Serializable for GetStarsRevenueAdsAccountUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarsRevenueAdsAccountUrl {
    type Return = crate::enums::payments::StarsRevenueAdsAccountUrl;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarsTransactionsByID {
    pub ton: bool,
    pub peer: crate::enums::InputPeer,
    pub id: Vec<crate::enums::InputStarsTransaction>,
}
impl crate::Identifiable for GetStarsTransactionsByID {
    const CONSTRUCTOR_ID: u32 = 0x2dca16b8;
}
impl crate::Serializable for GetStarsTransactionsByID {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.ton { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarsTransactionsByID {
    type Return = crate::enums::payments::StarsStatus;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarsGiftOptions {
    pub user_id: Option<crate::enums::InputUser>,
}
impl crate::Identifiable for GetStarsGiftOptions {
    const CONSTRUCTOR_ID: u32 = 0xd3c96bc8;
}
impl crate::Serializable for GetStarsGiftOptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.user_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.user_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetStarsGiftOptions {
    type Return = Vec<crate::enums::StarsGiftOption>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarsSubscriptions {
    pub missing_balance: bool,
    pub peer: crate::enums::InputPeer,
    pub offset: String,
}
impl crate::Identifiable for GetStarsSubscriptions {
    const CONSTRUCTOR_ID: u32 = 0x032512c5;
}
impl crate::Serializable for GetStarsSubscriptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.missing_balance { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.offset.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarsSubscriptions {
    type Return = crate::enums::payments::StarsStatus;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChangeStarsSubscription {
    pub peer: crate::enums::InputPeer,
    pub subscription_id: String,
    pub canceled: Option<bool>,
}
impl crate::Identifiable for ChangeStarsSubscription {
    const CONSTRUCTOR_ID: u32 = 0xc7770878;
}
impl crate::Serializable for ChangeStarsSubscription {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.canceled.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.subscription_id.serialize(buf);
        if let Some(ref v) = self.canceled { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ChangeStarsSubscription {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct FulfillStarsSubscription {
    pub peer: crate::enums::InputPeer,
    pub subscription_id: String,
}
impl crate::Identifiable for FulfillStarsSubscription {
    const CONSTRUCTOR_ID: u32 = 0xcc5bebb3;
}
impl crate::Serializable for FulfillStarsSubscription {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.subscription_id.serialize(buf);
    }
}
impl crate::RemoteCall for FulfillStarsSubscription {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarsGiveawayOptions {}
impl crate::Identifiable for GetStarsGiveawayOptions {
    const CONSTRUCTOR_ID: u32 = 0xbd1efd3e;
}
impl crate::Serializable for GetStarsGiveawayOptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarsGiveawayOptions {
    type Return = Vec<crate::enums::StarsGiveawayOption>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarGifts {
    pub hash: i32,
}
impl crate::Identifiable for GetStarGifts {
    const CONSTRUCTOR_ID: u32 = 0xc4563590;
}
impl crate::Serializable for GetStarGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarGifts {
    type Return = crate::enums::payments::StarGifts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveStarGift {
    pub unsave: bool,
    pub stargift: crate::enums::InputSavedStarGift,
}
impl crate::Identifiable for SaveStarGift {
    const CONSTRUCTOR_ID: u32 = 0x2a2a697c;
}
impl crate::Serializable for SaveStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.unsave { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.stargift.serialize(buf);
    }
}
impl crate::RemoteCall for SaveStarGift {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConvertStarGift {
    pub stargift: crate::enums::InputSavedStarGift,
}
impl crate::Identifiable for ConvertStarGift {
    const CONSTRUCTOR_ID: u32 = 0x74bf076b;
}
impl crate::Serializable for ConvertStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stargift.serialize(buf);
    }
}
impl crate::RemoteCall for ConvertStarGift {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct BotCancelStarsSubscription {
    pub restore: bool,
    pub user_id: crate::enums::InputUser,
    pub charge_id: String,
}
impl crate::Identifiable for BotCancelStarsSubscription {
    const CONSTRUCTOR_ID: u32 = 0x6dfa0622;
}
impl crate::Serializable for BotCancelStarsSubscription {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.restore { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.user_id.serialize(buf);
        self.charge_id.serialize(buf);
    }
}
impl crate::RemoteCall for BotCancelStarsSubscription {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetConnectedStarRefBots {
    pub peer: crate::enums::InputPeer,
    pub offset_date: Option<i32>,
    pub offset_link: Option<String>,
    pub limit: i32,
}
impl crate::Identifiable for GetConnectedStarRefBots {
    const CONSTRUCTOR_ID: u32 = 0x5869a553;
}
impl crate::Serializable for GetConnectedStarRefBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.offset_date.is_some() { _flag_flags |= 1 << 2; }
        if self.offset_link.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.offset_date { v.serialize(buf); }
        if let Some(ref v) = self.offset_link { v.serialize(buf); }
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetConnectedStarRefBots {
    type Return = crate::enums::payments::ConnectedStarRefBots;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetConnectedStarRefBot {
    pub peer: crate::enums::InputPeer,
    pub bot: crate::enums::InputUser,
}
impl crate::Identifiable for GetConnectedStarRefBot {
    const CONSTRUCTOR_ID: u32 = 0xb7d998f0;
}
impl crate::Serializable for GetConnectedStarRefBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.bot.serialize(buf);
    }
}
impl crate::RemoteCall for GetConnectedStarRefBot {
    type Return = crate::enums::payments::ConnectedStarRefBots;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSuggestedStarRefBots {
    pub order_by_revenue: bool,
    pub order_by_date: bool,
    pub peer: crate::enums::InputPeer,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetSuggestedStarRefBots {
    const CONSTRUCTOR_ID: u32 = 0x0d6b48f7;
}
impl crate::Serializable for GetSuggestedStarRefBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.order_by_revenue { _flag_flags |= 1 << 0; }
        if self.order_by_date { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetSuggestedStarRefBots {
    type Return = crate::enums::payments::SuggestedStarRefBots;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConnectStarRefBot {
    pub peer: crate::enums::InputPeer,
    pub bot: crate::enums::InputUser,
}
impl crate::Identifiable for ConnectStarRefBot {
    const CONSTRUCTOR_ID: u32 = 0x7ed5348a;
}
impl crate::Serializable for ConnectStarRefBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.bot.serialize(buf);
    }
}
impl crate::RemoteCall for ConnectStarRefBot {
    type Return = crate::enums::payments::ConnectedStarRefBots;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditConnectedStarRefBot {
    pub revoked: bool,
    pub peer: crate::enums::InputPeer,
    pub link: String,
}
impl crate::Identifiable for EditConnectedStarRefBot {
    const CONSTRUCTOR_ID: u32 = 0xe4fca4a3;
}
impl crate::Serializable for EditConnectedStarRefBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.revoked { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.link.serialize(buf);
    }
}
impl crate::RemoteCall for EditConnectedStarRefBot {
    type Return = crate::enums::payments::ConnectedStarRefBots;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarGiftUpgradePreview {
    pub gift_id: i64,
}
impl crate::Identifiable for GetStarGiftUpgradePreview {
    const CONSTRUCTOR_ID: u32 = 0x9c9abcb1;
}
impl crate::Serializable for GetStarGiftUpgradePreview {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.gift_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarGiftUpgradePreview {
    type Return = crate::enums::payments::StarGiftUpgradePreview;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpgradeStarGift {
    pub keep_original_details: bool,
    pub stargift: crate::enums::InputSavedStarGift,
}
impl crate::Identifiable for UpgradeStarGift {
    const CONSTRUCTOR_ID: u32 = 0xaed6e4f5;
}
impl crate::Serializable for UpgradeStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.keep_original_details { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.stargift.serialize(buf);
    }
}
impl crate::RemoteCall for UpgradeStarGift {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TransferStarGift {
    pub stargift: crate::enums::InputSavedStarGift,
    pub to_id: crate::enums::InputPeer,
}
impl crate::Identifiable for TransferStarGift {
    const CONSTRUCTOR_ID: u32 = 0x7f18176a;
}
impl crate::Serializable for TransferStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stargift.serialize(buf);
        self.to_id.serialize(buf);
    }
}
impl crate::RemoteCall for TransferStarGift {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetUniqueStarGift {
    pub slug: String,
}
impl crate::Identifiable for GetUniqueStarGift {
    const CONSTRUCTOR_ID: u32 = 0xa1974d72;
}
impl crate::Serializable for GetUniqueStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for GetUniqueStarGift {
    type Return = crate::enums::payments::UniqueStarGift;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedStarGifts {
    pub exclude_unsaved: bool,
    pub exclude_saved: bool,
    pub exclude_unlimited: bool,
    pub exclude_unique: bool,
    pub sort_by_value: bool,
    pub exclude_upgradable: bool,
    pub exclude_unupgradable: bool,
    pub peer_color_available: bool,
    pub exclude_hosted: bool,
    pub peer: crate::enums::InputPeer,
    pub collection_id: Option<i32>,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetSavedStarGifts {
    const CONSTRUCTOR_ID: u32 = 0xa319e569;
}
impl crate::Serializable for GetSavedStarGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.exclude_unsaved { _flag_flags |= 1 << 0; }
        if self.exclude_saved { _flag_flags |= 1 << 1; }
        if self.exclude_unlimited { _flag_flags |= 1 << 2; }
        if self.exclude_unique { _flag_flags |= 1 << 4; }
        if self.sort_by_value { _flag_flags |= 1 << 5; }
        if self.exclude_upgradable { _flag_flags |= 1 << 7; }
        if self.exclude_unupgradable { _flag_flags |= 1 << 8; }
        if self.peer_color_available { _flag_flags |= 1 << 9; }
        if self.exclude_hosted { _flag_flags |= 1 << 10; }
        if self.collection_id.is_some() { _flag_flags |= 1 << 6; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.collection_id { v.serialize(buf); }
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedStarGifts {
    type Return = crate::enums::payments::SavedStarGifts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedStarGift {
    pub stargift: Vec<crate::enums::InputSavedStarGift>,
}
impl crate::Identifiable for GetSavedStarGift {
    const CONSTRUCTOR_ID: u32 = 0xb455a106;
}
impl crate::Serializable for GetSavedStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stargift.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedStarGift {
    type Return = crate::enums::payments::SavedStarGifts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarGiftWithdrawalUrl {
    pub stargift: crate::enums::InputSavedStarGift,
    pub tmp_password: Vec<u8>,
}
impl crate::Identifiable for GetStarGiftWithdrawalUrl {
    const CONSTRUCTOR_ID: u32 = 0xc8ca817b;
}
impl crate::Serializable for GetStarGiftWithdrawalUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        (_flag_flags as i32).serialize(buf);
        self.stargift.serialize(buf);
        self.tmp_password.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarGiftWithdrawalUrl {
    type Return = crate::enums::payments::StarGiftWithdrawalUrl;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleChatStarGiftNotifications {
    pub enabled: bool,
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for ToggleChatStarGiftNotifications {
    const CONSTRUCTOR_ID: u32 = 0x60eaefa1;
}
impl crate::Serializable for ToggleChatStarGiftNotifications {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.enabled { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleChatStarGiftNotifications {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleStarGiftsPinnedToTop {
    pub peer: crate::enums::InputPeer,
    pub stargift: Vec<crate::enums::InputSavedStarGift>,
}
impl crate::Identifiable for ToggleStarGiftsPinnedToTop {
    const CONSTRUCTOR_ID: u32 = 0x1513e7b0;
}
impl crate::Serializable for ToggleStarGiftsPinnedToTop {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.stargift.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleStarGiftsPinnedToTop {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanPurchaseStore {
    pub purpose: crate::enums::InputStorePaymentPurpose,
}
impl crate::Identifiable for CanPurchaseStore {
    const CONSTRUCTOR_ID: u32 = 0x4fdc5ea7;
}
impl crate::Serializable for CanPurchaseStore {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.purpose.serialize(buf);
    }
}
impl crate::RemoteCall for CanPurchaseStore {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetResaleStarGifts {
    pub sort_by_price: bool,
    pub sort_by_num: bool,
    pub for_craft: bool,
    pub stars_only: bool,
    pub ton_only: bool,
    pub fragment_only: bool,
    pub attributes_hash: Option<i64>,
    pub gift_id: i64,
    pub attributes: Option<Vec<crate::enums::StarGiftAttributeId>>,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetResaleStarGifts {
    const CONSTRUCTOR_ID: u32 = 0x7a5fa236;
}
impl crate::Serializable for GetResaleStarGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.sort_by_price { _flag_flags |= 1 << 1; }
        if self.sort_by_num { _flag_flags |= 1 << 2; }
        if self.for_craft { _flag_flags |= 1 << 4; }
        if self.stars_only { _flag_flags |= 1 << 5; }
        if self.ton_only { _flag_flags |= 1 << 6; }
        if self.fragment_only { _flag_flags |= 1 << 7; }
        if self.attributes_hash.is_some() { _flag_flags |= 1 << 0; }
        if self.attributes.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.attributes_hash { v.serialize(buf); }
        self.gift_id.serialize(buf);
        if let Some(ref v) = self.attributes { v.serialize(buf); }
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetResaleStarGifts {
    type Return = crate::enums::payments::ResaleStarGifts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateStarGiftPrice {
    pub stargift: crate::enums::InputSavedStarGift,
    pub resell_amount: crate::enums::StarsAmount,
}
impl crate::Identifiable for UpdateStarGiftPrice {
    const CONSTRUCTOR_ID: u32 = 0xedbe6ccb;
}
impl crate::Serializable for UpdateStarGiftPrice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stargift.serialize(buf);
        self.resell_amount.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateStarGiftPrice {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateStarGiftCollection {
    pub peer: crate::enums::InputPeer,
    pub title: String,
    pub stargift: Vec<crate::enums::InputSavedStarGift>,
}
impl crate::Identifiable for CreateStarGiftCollection {
    const CONSTRUCTOR_ID: u32 = 0x1f4a0e87;
}
impl crate::Serializable for CreateStarGiftCollection {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.title.serialize(buf);
        self.stargift.serialize(buf);
    }
}
impl crate::RemoteCall for CreateStarGiftCollection {
    type Return = crate::enums::StarGiftCollection;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateStarGiftCollection {
    pub peer: crate::enums::InputPeer,
    pub collection_id: i32,
    pub title: Option<String>,
    pub delete_stargift: Option<Vec<crate::enums::InputSavedStarGift>>,
    pub add_stargift: Option<Vec<crate::enums::InputSavedStarGift>>,
    pub order: Option<Vec<crate::enums::InputSavedStarGift>>,
}
impl crate::Identifiable for UpdateStarGiftCollection {
    const CONSTRUCTOR_ID: u32 = 0x4fddbee7;
}
impl crate::Serializable for UpdateStarGiftCollection {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.title.is_some() { _flag_flags |= 1 << 0; }
        if self.delete_stargift.is_some() { _flag_flags |= 1 << 1; }
        if self.add_stargift.is_some() { _flag_flags |= 1 << 2; }
        if self.order.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.collection_id.serialize(buf);
        if let Some(ref v) = self.title { v.serialize(buf); }
        if let Some(ref v) = self.delete_stargift { v.serialize(buf); }
        if let Some(ref v) = self.add_stargift { v.serialize(buf); }
        if let Some(ref v) = self.order { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateStarGiftCollection {
    type Return = crate::enums::StarGiftCollection;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderStarGiftCollections {
    pub peer: crate::enums::InputPeer,
    pub order: Vec<i32>,
}
impl crate::Identifiable for ReorderStarGiftCollections {
    const CONSTRUCTOR_ID: u32 = 0xc32af4cc;
}
impl crate::Serializable for ReorderStarGiftCollections {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderStarGiftCollections {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteStarGiftCollection {
    pub peer: crate::enums::InputPeer,
    pub collection_id: i32,
}
impl crate::Identifiable for DeleteStarGiftCollection {
    const CONSTRUCTOR_ID: u32 = 0xad5648e8;
}
impl crate::Serializable for DeleteStarGiftCollection {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.collection_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteStarGiftCollection {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarGiftCollections {
    pub peer: crate::enums::InputPeer,
    pub hash: i64,
}
impl crate::Identifiable for GetStarGiftCollections {
    const CONSTRUCTOR_ID: u32 = 0x981b91dd;
}
impl crate::Serializable for GetStarGiftCollections {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarGiftCollections {
    type Return = crate::enums::payments::StarGiftCollections;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetUniqueStarGiftValueInfo {
    pub slug: String,
}
impl crate::Identifiable for GetUniqueStarGiftValueInfo {
    const CONSTRUCTOR_ID: u32 = 0x4365af6b;
}
impl crate::Serializable for GetUniqueStarGiftValueInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for GetUniqueStarGiftValueInfo {
    type Return = crate::enums::payments::UniqueStarGiftValueInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckCanSendGift {
    pub gift_id: i64,
}
impl crate::Identifiable for CheckCanSendGift {
    const CONSTRUCTOR_ID: u32 = 0xc0c4edc9;
}
impl crate::Serializable for CheckCanSendGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.gift_id.serialize(buf);
    }
}
impl crate::RemoteCall for CheckCanSendGift {
    type Return = crate::enums::payments::CheckCanSendGiftResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarGiftAuctionState {
    pub auction: crate::enums::InputStarGiftAuction,
    pub version: i32,
}
impl crate::Identifiable for GetStarGiftAuctionState {
    const CONSTRUCTOR_ID: u32 = 0x5c9ff4d6;
}
impl crate::Serializable for GetStarGiftAuctionState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.auction.serialize(buf);
        self.version.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarGiftAuctionState {
    type Return = crate::enums::payments::StarGiftAuctionState;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarGiftAuctionAcquiredGifts {
    pub gift_id: i64,
}
impl crate::Identifiable for GetStarGiftAuctionAcquiredGifts {
    const CONSTRUCTOR_ID: u32 = 0x6ba2cbec;
}
impl crate::Serializable for GetStarGiftAuctionAcquiredGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.gift_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarGiftAuctionAcquiredGifts {
    type Return = crate::enums::payments::StarGiftAuctionAcquiredGifts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarGiftActiveAuctions {
    pub hash: i64,
}
impl crate::Identifiable for GetStarGiftActiveAuctions {
    const CONSTRUCTOR_ID: u32 = 0xa5d0514d;
}
impl crate::Serializable for GetStarGiftActiveAuctions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarGiftActiveAuctions {
    type Return = crate::enums::payments::StarGiftActiveAuctions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolveStarGiftOffer {
    pub decline: bool,
    pub offer_msg_id: i32,
}
impl crate::Identifiable for ResolveStarGiftOffer {
    const CONSTRUCTOR_ID: u32 = 0xe9ce781c;
}
impl crate::Serializable for ResolveStarGiftOffer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.decline { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.offer_msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for ResolveStarGiftOffer {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendStarGiftOffer {
    pub peer: crate::enums::InputPeer,
    pub slug: String,
    pub price: crate::enums::StarsAmount,
    pub duration: i32,
    pub random_id: i64,
    pub allow_paid_stars: Option<i64>,
}
impl crate::Identifiable for SendStarGiftOffer {
    const CONSTRUCTOR_ID: u32 = 0x8fb86b41;
}
impl crate::Serializable for SendStarGiftOffer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.allow_paid_stars.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.slug.serialize(buf);
        self.price.serialize(buf);
        self.duration.serialize(buf);
        self.random_id.serialize(buf);
        if let Some(ref v) = self.allow_paid_stars { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendStarGiftOffer {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStarGiftUpgradeAttributes {
    pub gift_id: i64,
}
impl crate::Identifiable for GetStarGiftUpgradeAttributes {
    const CONSTRUCTOR_ID: u32 = 0x6d038b58;
}
impl crate::Serializable for GetStarGiftUpgradeAttributes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.gift_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetStarGiftUpgradeAttributes {
    type Return = crate::enums::payments::StarGiftUpgradeAttributes;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCraftStarGifts {
    pub gift_id: i64,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetCraftStarGifts {
    const CONSTRUCTOR_ID: u32 = 0xfd05dd00;
}
impl crate::Serializable for GetCraftStarGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.gift_id.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetCraftStarGifts {
    type Return = crate::enums::payments::SavedStarGifts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CraftStarGift {
    pub stargift: Vec<crate::enums::InputSavedStarGift>,
}
impl crate::Identifiable for CraftStarGift {
    const CONSTRUCTOR_ID: u32 = 0xb0f9684f;
}
impl crate::Serializable for CraftStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stargift.serialize(buf);
    }
}
impl crate::RemoteCall for CraftStarGift {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCurrencyRates {}
impl crate::Identifiable for GetCurrencyRates {
    const CONSTRUCTOR_ID: u32 = 0xd35983e8;
}
impl crate::Serializable for GetCurrencyRates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetCurrencyRates {
    type Return = crate::enums::payments::CurrencyRates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetOnrampProviders {
    pub crypto_currency: Option<String>,
}
impl crate::Identifiable for GetOnrampProviders {
    const CONSTRUCTOR_ID: u32 = 0x3f3e00dc;
}
impl crate::Serializable for GetOnrampProviders {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.crypto_currency.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.crypto_currency { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetOnrampProviders {
    type Return = Vec<crate::enums::OnrampProviderInfo>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetOnrampBaseCurrencies {
    pub provider: String,
    pub crypto_currency: String,
}
impl crate::Identifiable for GetOnrampBaseCurrencies {
    const CONSTRUCTOR_ID: u32 = 0x1c8bedf3;
}
impl crate::Serializable for GetOnrampBaseCurrencies {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.provider.serialize(buf);
        self.crypto_currency.serialize(buf);
    }
}
impl crate::RemoteCall for GetOnrampBaseCurrencies {
    type Return = Vec<String>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetOnrampAvailability {
    pub provider: String,
    pub crypto_currency: String,
    pub base_currency: Option<String>,
}
impl crate::Identifiable for GetOnrampAvailability {
    const CONSTRUCTOR_ID: u32 = 0x2ec29951;
}
impl crate::Serializable for GetOnrampAvailability {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.base_currency.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.provider.serialize(buf);
        self.crypto_currency.serialize(buf);
        if let Some(ref v) = self.base_currency { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetOnrampAvailability {
    type Return = crate::enums::OnrampAvailability;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetOnrampLimits {
    pub provider: String,
    pub crypto_currency: String,
    pub base_currency: String,
    pub payment_method: Option<String>,
}
impl crate::Identifiable for GetOnrampLimits {
    const CONSTRUCTOR_ID: u32 = 0x80e851fd;
}
impl crate::Serializable for GetOnrampLimits {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.payment_method.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.provider.serialize(buf);
        self.crypto_currency.serialize(buf);
        self.base_currency.serialize(buf);
        if let Some(ref v) = self.payment_method { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetOnrampLimits {
    type Return = crate::enums::OnrampLimits;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetOnrampQuote {
    pub provider: String,
    pub crypto_currency: String,
    pub base_currency: String,
    pub base_amount: Option<String>,
    pub crypto_amount: Option<String>,
    pub payment_method: Option<String>,
}
impl crate::Identifiable for GetOnrampQuote {
    const CONSTRUCTOR_ID: u32 = 0xe06645fa;
}
impl crate::Serializable for GetOnrampQuote {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.base_amount.is_some() { _flag_flags |= 1 << 0; }
        if self.crypto_amount.is_some() { _flag_flags |= 1 << 1; }
        if self.payment_method.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.provider.serialize(buf);
        self.crypto_currency.serialize(buf);
        self.base_currency.serialize(buf);
        if let Some(ref v) = self.base_amount { v.serialize(buf); }
        if let Some(ref v) = self.crypto_amount { v.serialize(buf); }
        if let Some(ref v) = self.payment_method { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetOnrampQuote {
    type Return = crate::enums::OnrampQuote;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateOnrampSession {
    pub provider: String,
    pub crypto_currency: String,
    pub address: String,
    pub payment_method: Option<String>,
    pub base_currency: Option<String>,
    pub base_amount: Option<String>,
    pub memo: Option<String>,
    pub theme: Option<String>,
    pub success_return_url: Option<String>,
    pub fail_return_url: Option<String>,
    pub crypto_amount: Option<String>,
}
impl crate::Identifiable for CreateOnrampSession {
    const CONSTRUCTOR_ID: u32 = 0xa2197cf6;
}
impl crate::Serializable for CreateOnrampSession {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.payment_method.is_some() { _flag_flags |= 1 << 0; }
        if self.base_currency.is_some() { _flag_flags |= 1 << 1; }
        if self.base_amount.is_some() { _flag_flags |= 1 << 2; }
        if self.memo.is_some() { _flag_flags |= 1 << 3; }
        if self.theme.is_some() { _flag_flags |= 1 << 4; }
        if self.success_return_url.is_some() { _flag_flags |= 1 << 5; }
        if self.fail_return_url.is_some() { _flag_flags |= 1 << 6; }
        if self.crypto_amount.is_some() { _flag_flags |= 1 << 7; }
        (_flag_flags as i32).serialize(buf);
        self.provider.serialize(buf);
        self.crypto_currency.serialize(buf);
        self.address.serialize(buf);
        if let Some(ref v) = self.payment_method { v.serialize(buf); }
        if let Some(ref v) = self.base_currency { v.serialize(buf); }
        if let Some(ref v) = self.base_amount { v.serialize(buf); }
        if let Some(ref v) = self.memo { v.serialize(buf); }
        if let Some(ref v) = self.theme { v.serialize(buf); }
        if let Some(ref v) = self.success_return_url { v.serialize(buf); }
        if let Some(ref v) = self.fail_return_url { v.serialize(buf); }
        if let Some(ref v) = self.crypto_amount { v.serialize(buf); }
    }
}
impl crate::RemoteCall for CreateOnrampSession {
    type Return = crate::enums::OnrampSession;
}

#[derive(Clone, Debug, PartialEq)]
pub struct WithdrawStarGift {
    pub keep_on_profile: bool,
    pub stargift: crate::enums::InputSavedStarGift,
    pub tmp_password: Vec<u8>,
}
impl crate::Identifiable for WithdrawStarGift {
    const CONSTRUCTOR_ID: u32 = 0xec2030ae;
}
impl crate::Serializable for WithdrawStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.keep_on_profile { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.stargift.serialize(buf);
        self.tmp_password.serialize(buf);
    }
}
impl crate::RemoteCall for WithdrawStarGift {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DepositStarGift {
    pub hide_sender: bool,
    pub peer: crate::enums::InputPeer,
    pub slug: String,
}
impl crate::Identifiable for DepositStarGift {
    const CONSTRUCTOR_ID: u32 = 0xc0a2ea9f;
}
impl crate::Serializable for DepositStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.hide_sender { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for DepositStarGift {
    type Return = crate::enums::payments::StarGiftDepositPayload;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DisplayStarGift {
    pub peer: Option<crate::enums::InputPeer>,
    pub slug: String,
}
impl crate::Identifiable for DisplayStarGift {
    const CONSTRUCTOR_ID: u32 = 0x4aa5f0fe;
}
impl crate::Serializable for DisplayStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.peer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for DisplayStarGift {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteStarGift {
    pub stargift: crate::enums::InputSavedStarGift,
}
impl crate::Identifiable for DeleteStarGift {
    const CONSTRUCTOR_ID: u32 = 0x3cdaf8aa;
}
impl crate::Serializable for DeleteStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stargift.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteStarGift {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct WithdrawStarsRevenueToWallet {
    pub ton: bool,
    pub peer: crate::enums::InputPeer,
    pub amount: Option<i64>,
    pub tmp_password: Vec<u8>,
}
impl crate::Identifiable for WithdrawStarsRevenueToWallet {
    const CONSTRUCTOR_ID: u32 = 0x5717e709;
}
impl crate::Serializable for WithdrawStarsRevenueToWallet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.ton { _flag_flags |= 1 << 0; }
        if self.amount.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.amount { v.serialize(buf); }
        self.tmp_password.serialize(buf);
    }
}
impl crate::RemoteCall for WithdrawStarsRevenueToWallet {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct BuyStarGiftOnchain {
    pub show_name: bool,
    pub slug: String,
    pub expected_amount: i64,
    pub peer: Option<crate::enums::InputPeer>,
    pub message: Option<crate::enums::TextWithEntities>,
}
impl crate::Identifiable for BuyStarGiftOnchain {
    const CONSTRUCTOR_ID: u32 = 0x5c76a369;
}
impl crate::Serializable for BuyStarGiftOnchain {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.show_name { _flag_flags |= 1 << 2; }
        if self.peer.is_some() { _flag_flags |= 1 << 0; }
        if self.message.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.slug.serialize(buf);
        self.expected_amount.serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        if let Some(ref v) = self.message { v.serialize(buf); }
    }
}
impl crate::RemoteCall for BuyStarGiftOnchain {
    type Return = crate::enums::payments::StarGiftOnchainSalePayload;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateStarGiftOnchainPrice {
    pub slug: String,
    pub amount: i64,
}
impl crate::Identifiable for UpdateStarGiftOnchainPrice {
    const CONSTRUCTOR_ID: u32 = 0xc240e3cf;
}
impl crate::Serializable for UpdateStarGiftOnchainPrice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
        self.amount.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateStarGiftOnchainPrice {
    type Return = crate::enums::payments::StarGiftOnchainSalePayload;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CancelStarGiftOnchainSale {
    pub slug: String,
}
impl crate::Identifiable for CancelStarGiftOnchainSale {
    const CONSTRUCTOR_ID: u32 = 0xa24f493a;
}
impl crate::Serializable for CancelStarGiftOnchainSale {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for CancelStarGiftOnchainSale {
    type Return = crate::enums::payments::StarGiftOnchainSalePayload;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendStarGiftOnchainOffer {
    pub slug: String,
    pub amount: i64,
    pub duration: i32,
    pub random_id: i64,
}
impl crate::Identifiable for SendStarGiftOnchainOffer {
    const CONSTRUCTOR_ID: u32 = 0xb57d903e;
}
impl crate::Serializable for SendStarGiftOnchainOffer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
        self.amount.serialize(buf);
        self.duration.serialize(buf);
        self.random_id.serialize(buf);
    }
}
impl crate::RemoteCall for SendStarGiftOnchainOffer {
    type Return = crate::enums::payments::StarGiftOnchainOfferTx;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcceptStarGiftOnchainOffer {
    pub offer_msg_id: i32,
}
impl crate::Identifiable for AcceptStarGiftOnchainOffer {
    const CONSTRUCTOR_ID: u32 = 0xfbba9ede;
}
impl crate::Serializable for AcceptStarGiftOnchainOffer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.offer_msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for AcceptStarGiftOnchainOffer {
    type Return = crate::enums::payments::StarGiftOnchainOfferTx;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeclineStarGiftOnchainOffer {
    pub offer_msg_id: i32,
}
impl crate::Identifiable for DeclineStarGiftOnchainOffer {
    const CONSTRUCTOR_ID: u32 = 0x5a1186a6;
}
impl crate::Serializable for DeclineStarGiftOnchainOffer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.offer_msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeclineStarGiftOnchainOffer {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CancelStarGiftOnchainOffer {
    pub offer_msg_id: i32,
}
impl crate::Identifiable for CancelStarGiftOnchainOffer {
    const CONSTRUCTOR_ID: u32 = 0x1c12babc;
}
impl crate::Serializable for CancelStarGiftOnchainOffer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.offer_msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for CancelStarGiftOnchainOffer {
    type Return = crate::enums::payments::StarGiftOnchainOfferTx;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetResaleStarGiftsMerged {
    pub sort_by_price: bool,
    pub sort_by_num: bool,
    pub sort_desc: bool,
    pub stars_only: bool,
    pub ton_only: bool,
    pub attributes_hash: Option<i64>,
    pub gift_ids: Vec<i64>,
    pub attributes: Option<Vec<crate::enums::StarGiftAttributeId>>,
    pub query: Option<String>,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetResaleStarGiftsMerged {
    const CONSTRUCTOR_ID: u32 = 0x6d2df2ad;
}
impl crate::Serializable for GetResaleStarGiftsMerged {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.sort_by_price { _flag_flags |= 1 << 1; }
        if self.sort_by_num { _flag_flags |= 1 << 2; }
        if self.sort_desc { _flag_flags |= 1 << 4; }
        if self.stars_only { _flag_flags |= 1 << 5; }
        if self.ton_only { _flag_flags |= 1 << 6; }
        if self.attributes_hash.is_some() { _flag_flags |= 1 << 0; }
        if self.attributes.is_some() { _flag_flags |= 1 << 3; }
        if self.query.is_some() { _flag_flags |= 1 << 7; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.attributes_hash { v.serialize(buf); }
        self.gift_ids.serialize(buf);
        if let Some(ref v) = self.attributes { v.serialize(buf); }
        if let Some(ref v) = self.query { v.serialize(buf); }
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetResaleStarGiftsMerged {
    type Return = crate::enums::payments::ResaleStarGifts;
}

