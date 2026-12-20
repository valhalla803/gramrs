pub mod browser;
pub mod calls;
pub mod crypto;
pub mod client;
pub mod db;
pub mod dispatcher;
pub mod errors;
pub mod filters;
pub mod http;
pub mod keyboards;
pub mod tl_api;
pub mod types;
pub mod v3_types;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

/// Direct access to GramRs Turbo AES-256-IGE encryption (untouched `gramrs-crypto` engine).
#[pyfunction]
fn aes_ige_encrypt<'py>(
    py: Python<'py>,
    data: &[u8],
    key: &[u8],
    iv: &[u8],
) -> PyResult<Bound<'py, PyBytes>> {
    let key_arr: &[u8; 32] = key
        .try_into()
        .map_err(|_| PyValueError::new_err("key must be exactly 32 bytes"))?;
    let iv_arr: &[u8; 32] = iv
        .try_into()
        .map_err(|_| PyValueError::new_err("iv must be exactly 32 bytes"))?;
    let out = py
        .detach(|| gramrs_crypto::aes_ige_encrypt(data, key_arr, iv_arr))
        .map_err(PyValueError::new_err)?;
    Ok(PyBytes::new(py, &out))
}

/// Direct access to GramRs Turbo AES-256-IGE decryption (untouched `gramrs-crypto` engine).
#[pyfunction]
fn aes_ige_decrypt<'py>(
    py: Python<'py>,
    data: &[u8],
    key: &[u8],
    iv: &[u8],
) -> PyResult<Bound<'py, PyBytes>> {
    let key_arr: &[u8; 32] = key
        .try_into()
        .map_err(|_| PyValueError::new_err("key must be exactly 32 bytes"))?;
    let iv_arr: &[u8; 32] = iv
        .try_into()
        .map_err(|_| PyValueError::new_err("iv must be exactly 32 bytes"))?;
    let out = py
        .detach(|| gramrs_crypto::aes_ige_decrypt(data, key_arr, iv_arr))
        .map_err(PyValueError::new_err)?;
    Ok(PyBytes::new(py, &out))
}

/// Parses Telegram HTML in Rust and returns `(plain_text, entity_count)`.
#[pyfunction]
fn parse_html(text: &str) -> (String, usize) {
    let (plain, ents) = gramrs_mtproto::parse_html(text);
    (plain, ents.len())
}

/// Parses Telegram Markdown in Rust and returns `(plain_text, entity_count)`.
#[pyfunction]
fn parse_markdown(text: &str) -> (String, usize) {
    let (plain, ents) = gramrs_mtproto::parse_markdown(text);
    (plain, ents.len())
}


/// Converts a Pyrogram session string into a native GramRs session string.
#[pyfunction]
fn import_pyrogram_session(session_string: &str) -> PyResult<String> {
    let sess = gramrs_mtproto::SessionData::from_pyrogram_session(session_string)
        .map_err(PyValueError::new_err)?;
    sess.to_session_string().map_err(PyValueError::new_err)
}

/// Converts a Telethon StringSession into a native GramRs session string.
#[pyfunction]
fn import_telethon_session(session_string: &str) -> PyResult<String> {
    let sess = gramrs_mtproto::SessionData::from_telethon_session(session_string)
        .map_err(PyValueError::new_err)?;
    sess.to_session_string().map_err(PyValueError::new_err)
}

#[pymodule]
fn gramrs(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Submodules
    errors::register_errors_submodule(py, m)?;
    filters::register_filters_submodule(py, m)?;
    db::register_db_submodule(py, m)?;
    http::register_http_submodule(py, m)?;
    calls::register_calls_submodule(py, m)?;
    crypto::register_crypto_submodule(py, m)?;
    browser::register_browser_submodule(py, m)?;

    // Core client & decorator
    m.add_class::<client::Client>()?;
    m.add_class::<client::HandlerDecorator>()?;

    // Bound domain types
    m.add_class::<types::Message>()?;
    m.add_class::<types::CallbackQuery>()?;
    m.add_class::<types::InlineQuery>()?;
    m.add_class::<types::Media>()?;
    m.add_class::<types::User>()?;
    m.add_class::<types::Chat>()?;
    m.add_class::<types::ChatMember>()?;
    m.add_class::<types::ChatPermissions>()?;
    m.add_class::<types::ChatPrivileges>()?;
    m.add_class::<types::ForumTopic>()?;
    m.add_class::<types::Dialog>()?;
    m.add_class::<types::Poll>()?;
    m.add_class::<types::PollOption>()?;
    m.add_class::<types::InviteLink>()?;
    m.add_class::<types::BotCommand>()?;
    m.add_class::<types::SentCode>()?;
    m.add_class::<types::QrLogin>()?;
    m.add_class::<types::ChatMemberUpdated>()?;
    m.add_class::<types::ChatJoinRequest>()?;
    m.add_class::<types::MessageReaction>()?;
    m.add_class::<types::DeletedMessages>()?;
    m.add_class::<types::StoppedMessageGeneration>()?;

    // Keyboards & inline results
    m.add_class::<keyboards::InlineKeyboardButton>()?;
    m.add_class::<keyboards::InlineKeyboardMarkup>()?;
    m.add_class::<keyboards::KeyboardButton>()?;
    m.add_class::<keyboards::ReplyKeyboardMarkup>()?;
    m.add_class::<keyboards::ReplyKeyboardRemove>()?;
    m.add_class::<keyboards::ForceReply>()?;
    m.add_class::<keyboards::Button>()?;
    m.add_class::<keyboards::InlineKeyboard>()?;
    m.add_class::<keyboards::InlineQueryResultArticle>()?;
    m.add_class::<keyboards::InputMedia>()?;

    // Crypto & formatting utilities
    m.add_function(wrap_pyfunction!(aes_ige_encrypt, m)?)?;
    m.add_function(wrap_pyfunction!(aes_ige_decrypt, m)?)?;
    m.add_function(wrap_pyfunction!(parse_html, m)?)?;
    m.add_function(wrap_pyfunction!(parse_markdown, m)?)?;


    // GramRs v3 complete domain types
    m.add_class::<v3_types::Authorization>()?;
    m.add_class::<v3_types::EmojiStatus>()?;
    m.add_class::<v3_types::Birthday>()?;
    m.add_class::<v3_types::Photo>()?;
    m.add_class::<v3_types::Story>()?;
    m.add_class::<v3_types::StoryAlbum>()?;
    m.add_class::<v3_types::StarsBalance>()?;
    m.add_class::<v3_types::StarsTransaction>()?;
    m.add_class::<v3_types::StarGift>()?;
    m.add_class::<v3_types::SavedStarGift>()?;
    m.add_class::<v3_types::GiftCode>()?;
    m.add_class::<v3_types::Boost>()?;
    m.add_class::<v3_types::MyBoost>()?;
    m.add_class::<v3_types::BoostsStatus>()?;
    m.add_class::<v3_types::Folder>()?;
    m.add_class::<v3_types::FolderInvite>()?;
    m.add_class::<v3_types::BusinessConnection>()?;
    m.add_class::<v3_types::BusinessChatLink>()?;
    m.add_class::<v3_types::QuickReply>()?;
    m.add_class::<v3_types::StickerSet>()?;
    m.add_class::<v3_types::TranscribedAudio>()?;
    m.add_class::<v3_types::AvailableEffect>()?;
    m.add_class::<v3_types::ReadParticipant>()?;
    m.add_class::<v3_types::MessageViews>()?;
    m.add_class::<v3_types::AdminLogEvent>()?;
    m.add_class::<v3_types::BotInfo>()?;
    m.add_class::<v3_types::InlineBotResult>()?;
    m.add_class::<v3_types::InlineBotResults>()?;
    m.add_class::<v3_types::FoundContacts>()?;

    // GramRs v4 zero-gaps domain & event types
    m.add_class::<v3_types::PreCheckoutQuery>()?;
    m.add_class::<v3_types::ShippingQuery>()?;
    m.add_class::<v3_types::DeletedBusinessMessages>()?;
    m.add_class::<v3_types::ChatBoost>()?;
    m.add_class::<v3_types::ChosenInlineResult>()?;
    m.add_class::<v3_types::PrivacyRule>()?;
    m.add_class::<v3_types::GlobalPrivacySettings>()?;
    m.add_class::<v3_types::ChatInviteImporter>()?;
    m.add_class::<v3_types::StoryView>()?;
    m.add_class::<v3_types::StarGiftCollection>()?;
    m.add_class::<v3_types::PaymentForm>()?;
    m.add_class::<v3_types::UploadedFileInfo>()?;


    // Session migration utilities
    m.add_function(wrap_pyfunction!(import_pyrogram_session, m)?)?;
    m.add_function(wrap_pyfunction!(import_telethon_session, m)?)?;

    // Full Layer 222 Rust-native high-level API engine (`app.api.<ns>.<method>`)
    m.add_class::<tl_api::ApiRoot>()?;
    m.add_class::<tl_api::ApiNamespace>()?;
    m.add_class::<tl_api::ApiMethod>()?;
    m.add_class::<tl_api::TlTypes>()?;
    m.add_class::<tl_api::TlConstructor>()?;
    m.add_class::<tl_api::TlObject>()?;

    Ok(())
}
