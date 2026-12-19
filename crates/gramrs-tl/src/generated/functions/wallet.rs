#[derive(Clone, Debug, PartialEq)]
pub struct GetState {}
impl crate::Identifiable for GetState {
    const CONSTRUCTOR_ID: u32 = 0xab83b33a;
}
impl crate::Serializable for GetState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetState {
    type Return = crate::enums::WalletState;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetUserAddresses {
    pub force: bool,
    pub id: Vec<crate::enums::InputUser>,
    pub addresses: Vec<String>,
}
impl crate::Identifiable for GetUserAddresses {
    const CONSTRUCTOR_ID: u32 = 0x5275dfdd;
}
impl crate::Serializable for GetUserAddresses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.force { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        self.addresses.serialize(buf);
    }
}
impl crate::RemoteCall for GetUserAddresses {
    type Return = crate::enums::wallet::UserAddresses;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTransactions {
    pub inbound: bool,
    pub outbound: bool,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetTransactions {
    const CONSTRUCTOR_ID: u32 = 0xa8830a83;
}
impl crate::Serializable for GetTransactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.inbound { _flag_flags |= 1 << 0; }
        if self.outbound { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetTransactions {
    type Return = crate::enums::wallet::Transactions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTransactionsByIDs {
    pub id: Vec<String>,
}
impl crate::Identifiable for GetTransactionsByIDs {
    const CONSTRUCTOR_ID: u32 = 0x811ceab6;
}
impl crate::Serializable for GetTransactionsByIDs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetTransactionsByIDs {
    type Return = crate::enums::wallet::Transactions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTransactionsByMsgHash {
    pub msg_hash: Vec<String>,
}
impl crate::Identifiable for GetTransactionsByMsgHash {
    const CONSTRUCTOR_ID: u32 = 0xa6bb795d;
}
impl crate::Serializable for GetTransactionsByMsgHash {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.msg_hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetTransactionsByMsgHash {
    type Return = crate::enums::wallet::Transactions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportSecretPhrase {
    pub password: Option<crate::enums::InputCheckPasswordSRP>,
}
impl crate::Identifiable for ExportSecretPhrase {
    const CONSTRUCTOR_ID: u32 = 0x9077c9ac;
}
impl crate::Serializable for ExportSecretPhrase {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.password.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.password { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ExportSecretPhrase {
    type Return = crate::enums::wallet::SecretPhraseParts;
}

#[derive(Clone, Debug, PartialEq)]
pub struct FetchEncryptedSecretPhrasePart {
    pub token: String,
    pub public_key: Vec<u8>,
}
impl crate::Identifiable for FetchEncryptedSecretPhrasePart {
    const CONSTRUCTOR_ID: u32 = 0xf53925cf;
}
impl crate::Serializable for FetchEncryptedSecretPhrasePart {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.token.serialize(buf);
        self.public_key.serialize(buf);
    }
}
impl crate::RemoteCall for FetchEncryptedSecretPhrasePart {
    type Return = crate::enums::wallet::EncryptedSecretPhrasePart;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReplaceWallet {
    pub wallet: crate::enums::InputWalletReplacement,
    pub password: Option<crate::enums::InputCheckPasswordSRP>,
}
impl crate::Identifiable for ReplaceWallet {
    const CONSTRUCTOR_ID: u32 = 0xd8c72eec;
}
impl crate::Serializable for ReplaceWallet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.password.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.wallet.serialize(buf);
        if let Some(ref v) = self.password { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ReplaceWallet {
    type Return = crate::enums::WalletState;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DisableBackup {
    pub password: Option<crate::enums::InputCheckPasswordSRP>,
    pub new_public_key: Option<Vec<u8>>,
    pub proof: Option<crate::enums::WalletOwnershipProof>,
}
impl crate::Identifiable for DisableBackup {
    const CONSTRUCTOR_ID: u32 = 0x0b0bf0da;
}
impl crate::Serializable for DisableBackup {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.password.is_some() { _flag_flags |= 1 << 0; }
        if self.new_public_key.is_some() { _flag_flags |= 1 << 1; }
        if self.proof.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.password { v.serialize(buf); }
        if let Some(ref v) = self.new_public_key { v.serialize(buf); }
        if let Some(ref v) = self.proof { v.serialize(buf); }
    }
}
impl crate::RemoteCall for DisableBackup {
    type Return = crate::enums::WalletState;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBackupHolderDcs {}
impl crate::Identifiable for GetBackupHolderDcs {
    const CONSTRUCTOR_ID: u32 = 0xd179d494;
}
impl crate::Serializable for GetBackupHolderDcs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetBackupHolderDcs {
    type Return = Vec<crate::enums::wallet::HolderDc>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnableBackup {
    pub parts: Vec<Vec<u8>>,
    pub new_public_key: Option<Vec<u8>>,
    pub proof: Option<crate::enums::WalletOwnershipProof>,
}
impl crate::Identifiable for EnableBackup {
    const CONSTRUCTOR_ID: u32 = 0x4500c525;
}
impl crate::Serializable for EnableBackup {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.new_public_key.is_some() { _flag_flags |= 1 << 1; }
        if self.proof.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.parts.serialize(buf);
        if let Some(ref v) = self.new_public_key { v.serialize(buf); }
        if let Some(ref v) = self.proof { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EnableBackup {
    type Return = crate::enums::WalletState;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetProofChallenge {}
impl crate::Identifiable for GetProofChallenge {
    const CONSTRUCTOR_ID: u32 = 0x2025e697;
}
impl crate::Serializable for GetProofChallenge {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetProofChallenge {
    type Return = crate::enums::wallet::ProofChallenge;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendTransfer {
    pub data_normal: Vec<u8>,
    pub data_gasless: Option<Vec<u8>>,
    pub user_id: crate::enums::InputUser,
    pub random_id: i64,
}
impl crate::Identifiable for SendTransfer {
    const CONSTRUCTOR_ID: u32 = 0xd9e5d9e2;
}
impl crate::Serializable for SendTransfer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.data_gasless.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.data_normal.serialize(buf);
        if let Some(ref v) = self.data_gasless { v.serialize(buf); }
        self.user_id.serialize(buf);
        self.random_id.serialize(buf);
    }
}
impl crate::RemoteCall for SendTransfer {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGaslessInfo {}
impl crate::Identifiable for GetGaslessInfo {
    const CONSTRUCTOR_ID: u32 = 0x742df0a1;
}
impl crate::Serializable for GetGaslessInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetGaslessInfo {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetExistingWaltBalance {}
impl crate::Identifiable for GetExistingWaltBalance {
    const CONSTRUCTOR_ID: u32 = 0x691f4360;
}
impl crate::Serializable for GetExistingWaltBalance {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetExistingWaltBalance {
    type Return = crate::enums::wallet::ExistingBalance;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetNfts {
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetNfts {
    const CONSTRUCTOR_ID: u32 = 0x8c12f3a4;
}
impl crate::Serializable for GetNfts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetNfts {
    type Return = crate::enums::wallet::NftItems;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectCreateSession {
    pub dapp_client_id: String,
    pub manifest_url: String,
}
impl crate::Identifiable for TonConnectCreateSession {
    const CONSTRUCTOR_ID: u32 = 0xcc931046;
}
impl crate::Serializable for TonConnectCreateSession {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.dapp_client_id.serialize(buf);
        self.manifest_url.serialize(buf);
    }
}
impl crate::RemoteCall for TonConnectCreateSession {
    type Return = crate::enums::TonConnectSession;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectRegisterKey {
    pub session_id: i64,
    pub client_id: String,
}
impl crate::Identifiable for TonConnectRegisterKey {
    const CONSTRUCTOR_ID: u32 = 0x338bcf1c;
}
impl crate::Serializable for TonConnectRegisterKey {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.session_id.serialize(buf);
        self.client_id.serialize(buf);
    }
}
impl crate::RemoteCall for TonConnectRegisterKey {
    type Return = crate::enums::wallet::TonConnectChallenge;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectSubmitConnectResult {
    pub error: bool,
    pub session_id: i64,
    pub challenge_answer: Vec<u8>,
    pub body: Vec<u8>,
    pub trace_id: Option<String>,
}
impl crate::Identifiable for TonConnectSubmitConnectResult {
    const CONSTRUCTOR_ID: u32 = 0xc2c00779;
}
impl crate::Serializable for TonConnectSubmitConnectResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.error { _flag_flags |= 1 << 0; }
        if self.trace_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.session_id.serialize(buf);
        self.challenge_answer.serialize(buf);
        self.body.serialize(buf);
        if let Some(ref v) = self.trace_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for TonConnectSubmitConnectResult {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectGetPending {
    pub dapp_client_id: Option<String>,
    pub session_id: Option<i64>,
}
impl crate::Identifiable for TonConnectGetPending {
    const CONSTRUCTOR_ID: u32 = 0x11aee065;
}
impl crate::Serializable for TonConnectGetPending {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.dapp_client_id.is_some() { _flag_flags |= 1 << 0; }
        if self.session_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.dapp_client_id { v.serialize(buf); }
        if let Some(ref v) = self.session_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for TonConnectGetPending {
    type Return = crate::enums::wallet::TonConnectPending;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectClaimRequest {
    pub declined: bool,
    pub session_id: i64,
    pub msg_id: i32,
    pub app_request_id: String,
    pub challenge_answer: Option<Vec<u8>>,
}
impl crate::Identifiable for TonConnectClaimRequest {
    const CONSTRUCTOR_ID: u32 = 0x66b57b41;
}
impl crate::Serializable for TonConnectClaimRequest {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.declined { _flag_flags |= 1 << 1; }
        if self.challenge_answer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.session_id.serialize(buf);
        self.msg_id.serialize(buf);
        self.app_request_id.serialize(buf);
        if let Some(ref v) = self.challenge_answer { v.serialize(buf); }
    }
}
impl crate::RemoteCall for TonConnectClaimRequest {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectSubmitResponse {
    pub session_id: i64,
    pub msg_id: i32,
    pub body: Vec<u8>,
    pub trace_id: Option<String>,
}
impl crate::Identifiable for TonConnectSubmitResponse {
    const CONSTRUCTOR_ID: u32 = 0xfac67d3c;
}
impl crate::Serializable for TonConnectSubmitResponse {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.trace_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.session_id.serialize(buf);
        self.msg_id.serialize(buf);
        self.body.serialize(buf);
        if let Some(ref v) = self.trace_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for TonConnectSubmitResponse {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectNextEventId {
    pub session_id: i64,
}
impl crate::Identifiable for TonConnectNextEventId {
    const CONSTRUCTOR_ID: u32 = 0x775d7244;
}
impl crate::Serializable for TonConnectNextEventId {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.session_id.serialize(buf);
    }
}
impl crate::RemoteCall for TonConnectNextEventId {
    type Return = crate::enums::TonConnectNextEventId;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectCloseSession {
    pub session_id: i64,
    pub body: Option<Vec<u8>>,
}
impl crate::Identifiable for TonConnectCloseSession {
    const CONSTRUCTOR_ID: u32 = 0xd63f61ce;
}
impl crate::Serializable for TonConnectCloseSession {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.body.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.session_id.serialize(buf);
        if let Some(ref v) = self.body { v.serialize(buf); }
    }
}
impl crate::RemoteCall for TonConnectCloseSession {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectGetSessions {}
impl crate::Identifiable for TonConnectGetSessions {
    const CONSTRUCTOR_ID: u32 = 0xa7ffb56e;
}
impl crate::Serializable for TonConnectGetSessions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for TonConnectGetSessions {
    type Return = crate::enums::wallet::TonConnectSessions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetCardStickers {
    pub stickers: Vec<crate::enums::InputWalletCardSticker>,
    pub bg_nft_address: Option<String>,
}
impl crate::Identifiable for SetCardStickers {
    const CONSTRUCTOR_ID: u32 = 0x068509ac;
}
impl crate::Serializable for SetCardStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.bg_nft_address.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.stickers.serialize(buf);
        if let Some(ref v) = self.bg_nft_address { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetCardStickers {
    type Return = crate::enums::wallet::Card;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStakingInfo {}
impl crate::Identifiable for GetStakingInfo {
    const CONSTRUCTOR_ID: u32 = 0xa75d90fb;
}
impl crate::Serializable for GetStakingInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetStakingInfo {
    type Return = crate::enums::wallet::StakingInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stake {
    pub stake_all: bool,
    pub amount: i64,
}
impl crate::Identifiable for Stake {
    const CONSTRUCTOR_ID: u32 = 0x321d6b4f;
}
impl crate::Serializable for Stake {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.stake_all { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.amount.serialize(buf);
    }
}
impl crate::RemoteCall for Stake {
    type Return = crate::enums::wallet::StakingPrepared;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Unstake {
    pub withdraw_all: bool,
    pub amount: i64,
}
impl crate::Identifiable for Unstake {
    const CONSTRUCTOR_ID: u32 = 0xf46f432c;
}
impl crate::Serializable for Unstake {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.withdraw_all { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.amount.serialize(buf);
    }
}
impl crate::RemoteCall for Unstake {
    type Return = crate::enums::wallet::StakingPrepared;
}

