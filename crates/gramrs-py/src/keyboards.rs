use gramrs_mtproto::{
    InlineButtonSpec, InlineResultArticleSpec, InputAlbumItem, ReplyButtonSpec, ReplyMarkupInput,
};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;

#[pyclass(get_all, set_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct InlineKeyboardButton {
    pub text: String,
    pub callback_data: Option<String>,
    pub url: Option<String>,
    pub switch_inline_query: Option<String>,
    pub switch_inline_query_current_chat: Option<String>,
    pub web_app_url: Option<String>,
    pub copy_text: Option<String>,
    pub style: Option<String>,
    pub icon_custom_emoji_id: Option<i64>,
}

#[pymethods]
impl InlineKeyboardButton {
    #[new]
    #[pyo3(signature = (
        text,
        callback_data=None,
        url=None,
        switch_inline_query=None,
        switch_inline_query_current_chat=None,
        web_app_url=None,
        copy_text=None,
        style=None,
        icon_custom_emoji_id=None
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        text: String,
        callback_data: Option<String>,
        url: Option<String>,
        switch_inline_query: Option<String>,
        switch_inline_query_current_chat: Option<String>,
        web_app_url: Option<String>,
        copy_text: Option<String>,
        style: Option<String>,
        icon_custom_emoji_id: Option<i64>,
    ) -> Self {
        Self {
            text,
            callback_data,
            url,
            switch_inline_query,
            switch_inline_query_current_chat,
            web_app_url,
            copy_text,
            style,
            icon_custom_emoji_id,
        }
    }

    fn __repr__(&self) -> String {
        format!("InlineKeyboardButton(text={:?})", self.text)
    }
}

impl InlineKeyboardButton {
    pub fn to_spec(&self) -> InlineButtonSpec {
        InlineButtonSpec {
            text: self.text.clone(),
            callback_data: self.callback_data.as_ref().map(|s| s.as_bytes().to_vec()),
            url: self.url.clone(),
            switch_inline_query: self.switch_inline_query.clone(),
            switch_inline_query_current_chat: self.switch_inline_query_current_chat.clone(),
            web_app_url: self.web_app_url.clone(),
            copy_text: self.copy_text.clone(),
            style: self.style.clone(),
            icon_custom_emoji_id: self.icon_custom_emoji_id,
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct InlineKeyboardMarkup {
    pub inline_keyboard: Vec<Vec<InlineKeyboardButton>>,
}

#[pymethods]
impl InlineKeyboardMarkup {
    #[new]
    pub fn new(inline_keyboard: Vec<Vec<InlineKeyboardButton>>) -> Self {
        Self { inline_keyboard }
    }

    fn __repr__(&self) -> String {
        format!("InlineKeyboardMarkup(rows={})", self.inline_keyboard.len())
    }
}

impl InlineKeyboardMarkup {
    pub fn to_input(&self) -> ReplyMarkupInput {
        ReplyMarkupInput::Inline {
            rows: self
                .inline_keyboard
                .iter()
                .map(|row| row.iter().map(|b| b.to_spec()).collect())
                .collect(),
        }
    }
}

#[pyclass(get_all, set_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct KeyboardButton {
    pub text: String,
    pub request_contact: bool,
    pub request_location: bool,
    pub request_poll: Option<bool>,
    pub web_app_url: Option<String>,
}

#[pymethods]
impl KeyboardButton {
    #[new]
    #[pyo3(signature = (text, request_contact=false, request_location=false, request_poll=None, web_app_url=None))]
    pub fn new(
        text: String,
        request_contact: bool,
        request_location: bool,
        request_poll: Option<bool>,
        web_app_url: Option<String>,
    ) -> Self {
        Self {
            text,
            request_contact,
            request_location,
            request_poll,
            web_app_url,
        }
    }

    fn __repr__(&self) -> String {
        format!("KeyboardButton(text={:?})", self.text)
    }
}

impl KeyboardButton {
    pub fn to_spec(&self) -> ReplyButtonSpec {
        ReplyButtonSpec {
            text: self.text.clone(),
            request_contact: self.request_contact,
            request_location: self.request_location,
            request_poll: self.request_poll,
            web_app_url: self.web_app_url.clone(),
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct ReplyKeyboardMarkup {
    pub keyboard: Vec<Vec<KeyboardButton>>,
    pub resize_keyboard: bool,
    pub one_time_keyboard: bool,
    pub selective: bool,
    pub is_persistent: bool,
    pub placeholder: Option<String>,
}

#[pymethods]
impl ReplyKeyboardMarkup {
    #[new]
    #[pyo3(signature = (keyboard, resize_keyboard=true, one_time_keyboard=false, selective=false, is_persistent=false, placeholder=None))]
    pub fn new(
        keyboard: Vec<Vec<KeyboardButton>>,
        resize_keyboard: bool,
        one_time_keyboard: bool,
        selective: bool,
        is_persistent: bool,
        placeholder: Option<String>,
    ) -> Self {
        Self {
            keyboard,
            resize_keyboard,
            one_time_keyboard,
            selective,
            is_persistent,
            placeholder,
        }
    }
}

impl ReplyKeyboardMarkup {
    pub fn to_input(&self) -> ReplyMarkupInput {
        ReplyMarkupInput::Keyboard {
            rows: self
                .keyboard
                .iter()
                .map(|row| row.iter().map(|b| b.to_spec()).collect())
                .collect(),
            resize: self.resize_keyboard,
            single_use: self.one_time_keyboard,
            selective: self.selective,
            persistent: self.is_persistent,
            placeholder: self.placeholder.clone(),
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct ReplyKeyboardRemove {
    pub selective: bool,
}

#[pymethods]
impl ReplyKeyboardRemove {
    #[new]
    #[pyo3(signature = (selective=false))]
    pub fn new(selective: bool) -> Self {
        Self { selective }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct ForceReply {
    pub single_use: bool,
    pub selective: bool,
    pub placeholder: Option<String>,
}

#[pymethods]
impl ForceReply {
    #[new]
    #[pyo3(signature = (single_use=false, selective=false, placeholder=None))]
    pub fn new(single_use: bool, selective: bool, placeholder: Option<String>) -> Self {
        Self {
            single_use,
            selective,
            placeholder,
        }
    }
}

/// Telethon-style ergonomic button factory (`Button.inline(...)`, `Button.url(...)`, `Button.clear()`).
#[pyclass]
pub struct Button;

#[pymethods]
impl Button {
    #[staticmethod]
    pub fn inline(text: String, data: Option<String>) -> InlineKeyboardButton {
        let cb = data.unwrap_or_else(|| text.clone());
        InlineKeyboardButton::new(text, Some(cb), None, None, None, None, None, None, None)
    }

    #[staticmethod]
    pub fn url(text: String, url: String) -> InlineKeyboardButton {
        InlineKeyboardButton::new(text, None, Some(url), None, None, None, None, None, None)
    }

    #[staticmethod]
    #[pyo3(signature = (text, query="".to_string(), same_peer=false))]
    pub fn switch_inline(text: String, query: String, same_peer: bool) -> InlineKeyboardButton {
        if same_peer {
            InlineKeyboardButton::new(text, None, None, None, Some(query), None, None, None, None)
        } else {
            InlineKeyboardButton::new(text, None, None, Some(query), None, None, None, None, None)
        }
    }

    #[staticmethod]
    pub fn web_app(text: String, url: String) -> InlineKeyboardButton {
        InlineKeyboardButton::new(text, None, None, None, None, Some(url), None, None, None)
    }

    #[staticmethod]
    pub fn copy(text: String, copy_text: String) -> InlineKeyboardButton {
        InlineKeyboardButton::new(text, None, None, None, None, None, Some(copy_text), None, None)
    }

    #[staticmethod]
    #[pyo3(signature = (text, request_contact=false, request_location=false))]
    pub fn text(text: String, request_contact: bool, request_location: bool) -> KeyboardButton {
        KeyboardButton::new(text, request_contact, request_location, None, None)
    }

    #[staticmethod]
    #[pyo3(signature = (selective=false))]
    pub fn clear(selective: bool) -> ReplyKeyboardRemove {
        ReplyKeyboardRemove::new(selective)
    }

    #[staticmethod]
    #[pyo3(signature = (single_use=false, selective=false, placeholder=None))]
    pub fn force_reply(
        single_use: bool,
        selective: bool,
        placeholder: Option<String>,
    ) -> ForceReply {
        ForceReply::new(single_use, selective, placeholder)
    }
}

/// Fluent inline keyboard builder (`InlineKeyboard().row(("Yes", "y"), ("No", "n")).build()`).
#[pyclass(from_py_object)]
#[derive(Clone, Debug, Default)]
pub struct InlineKeyboard {
    rows: Vec<Vec<InlineKeyboardButton>>,
}

#[pymethods]
impl InlineKeyboard {
    #[new]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a row of `(text, callback_data)` tuples or `InlineKeyboardButton` objects.
    #[pyo3(signature = (*buttons))]
    pub fn row<'py>(
        mut slf: PyRefMut<'py, Self>,
        buttons: &Bound<'py, pyo3::types::PyTuple>,
    ) -> PyResult<PyRefMut<'py, Self>> {
        let mut row = Vec::with_capacity(buttons.len());
        for item in buttons.iter() {
            if let Ok(btn) = item.extract::<InlineKeyboardButton>() {
                row.push(btn);
            } else if let Ok((text, data)) = item.extract::<(String, String)>() {
                row.push(InlineKeyboardButton::new(
                    text,
                    Some(data),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                ));
            } else {
                return Err(PyTypeError::new_err(
                    "row() items must be InlineKeyboardButton or (text, callback_data) tuples",
                ));
            }
        }
        slf.rows.push(row);
        Ok(slf)
    }

    pub fn url(mut slf: PyRefMut<'_, Self>, text: String, url: String) -> PyRefMut<'_, Self> {
        slf.rows
            .push(vec![InlineKeyboardButton::new(text, None, Some(url), None, None, None, None, None, None)]);
        slf
    }

    pub fn build(&self) -> InlineKeyboardMarkup {
        InlineKeyboardMarkup::new(self.rows.clone())
    }
}

#[pyclass(from_py_object)]
#[derive(Clone, Debug)]
pub struct InlineQueryResultArticle {
    #[pyo3(get, set)]
    pub id: String,
    #[pyo3(get, set)]
    pub title: String,
    #[pyo3(get, set)]
    pub message_text: String,
    #[pyo3(get, set)]
    pub parse_mode: Option<String>,
    #[pyo3(get, set)]
    pub description: Option<String>,
    #[pyo3(get, set)]
    pub url: Option<String>,
    #[pyo3(get, set)]
    pub thumb_url: Option<String>,
    #[pyo3(get, set)]
    pub reply_markup: Option<InlineKeyboardMarkup>,
    pub rich_message: Option<gramrs_mtproto::RichMessageInput>,
}

#[pymethods]
impl InlineQueryResultArticle {
    #[new]
    #[pyo3(signature = (
        id,
        title,
        message_text="",
        parse_mode=None,
        description=None,
        url=None,
        thumb_url=None,
        reply_markup=None,
        rich_markdown=None,
        rich_html=None,
        rich_blocks=None,
        files=None,
        rtl=false,
        noautolink=false
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        title: String,
        message_text: &str,
        parse_mode: Option<String>,
        description: Option<String>,
        url: Option<String>,
        thumb_url: Option<String>,
        reply_markup: Option<InlineKeyboardMarkup>,
        rich_markdown: Option<String>,
        rich_html: Option<String>,
        rich_blocks: Option<&Bound<'_, PyAny>>,
        files: Option<std::collections::HashMap<String, String>>,
        rtl: bool,
        noautolink: bool,
    ) -> PyResult<Self> {
        let rich_message = if rich_markdown.is_some() || rich_html.is_some() || rich_blocks.is_some() {
            Some(crate::types::build_rich_input_py(
                rich_markdown,
                rich_html,
                rich_blocks,
                files,
                rtl,
                noautolink,
                "InlineQueryResultArticle",
            )?)
        } else {
            None
        };
        Ok(Self {
            id,
            title,
            message_text: message_text.to_string(),
            parse_mode,
            description,
            url,
            thumb_url,
            reply_markup,
            rich_message,
        })
    }
}

impl InlineQueryResultArticle {
    pub fn to_spec(&self) -> InlineResultArticleSpec {
        InlineResultArticleSpec {
            id: self.id.clone(),
            title: self.title.clone(),
            message_text: self.message_text.clone(),
            parse_mode: self.parse_mode.clone(),
            description: self.description.clone(),
            url: self.url.clone(),
            thumb_url: self.thumb_url.clone(),
            reply_markup: self.reply_markup.as_ref().map(|m| m.to_input()),
            rich_message: self.rich_message.clone(),
        }
    }
}

#[pyclass(get_all, set_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct InputMedia {
    pub kind: String,
    pub media: String,
    pub caption: Option<String>,
    pub parse_mode: Option<String>,
}

#[pymethods]
impl InputMedia {
    #[new]
    #[pyo3(signature = (kind, media, caption=None, parse_mode=None))]
    pub fn new(
        kind: String,
        media: String,
        caption: Option<String>,
        parse_mode: Option<String>,
    ) -> Self {
        Self {
            kind,
            media,
            caption,
            parse_mode,
        }
    }
}

impl InputMedia {
    pub fn to_album_item(&self) -> InputAlbumItem {
        InputAlbumItem {
            kind: self.kind.clone(),
            source: self.media.clone(),
            caption: self.caption.clone(),
            parse_mode: self.parse_mode.clone(),
        }
    }
}

/// Extracts a `ReplyMarkupInput` from either `reply_markup` or Telethon-style `buttons`
/// (accepts `InlineKeyboardMarkup`, `InlineKeyboard`, `ReplyKeyboardMarkup`, `ReplyKeyboardRemove`,
/// `ForceReply`, or a raw 2D list of `InlineKeyboardButton` / `KeyboardButton`).
pub fn extract_reply_markup(
    reply_markup: Option<&Bound<'_, PyAny>>,
    buttons: Option<&Bound<'_, PyAny>>,
) -> PyResult<Option<ReplyMarkupInput>> {
    let Some(obj) = reply_markup.or(buttons) else {
        return Ok(None);
    };
    if obj.is_none() {
        return Ok(None);
    }
    if let Ok(m) = obj.extract::<InlineKeyboardMarkup>() {
        return Ok(Some(m.to_input()));
    }
    if let Ok(kb) = obj.extract::<InlineKeyboard>() {
        return Ok(Some(kb.build().to_input()));
    }
    if let Ok(m) = obj.extract::<ReplyKeyboardMarkup>() {
        return Ok(Some(m.to_input()));
    }
    if let Ok(m) = obj.extract::<ReplyKeyboardRemove>() {
        return Ok(Some(ReplyMarkupInput::Remove {
            selective: m.selective,
        }));
    }
    if let Ok(m) = obj.extract::<ForceReply>() {
        return Ok(Some(ReplyMarkupInput::ForceReply {
            single_use: m.single_use,
            selective: m.selective,
            placeholder: m.placeholder,
        }));
    }
    // Telethon-style 2D list of InlineKeyboardButton or KeyboardButton
    if let Ok(rows) = obj.extract::<Vec<Vec<InlineKeyboardButton>>>() {
        return Ok(Some(InlineKeyboardMarkup::new(rows).to_input()));
    }
    if let Ok(rows) = obj.extract::<Vec<Vec<KeyboardButton>>>() {
        return Ok(Some(
            ReplyKeyboardMarkup::new(rows, true, false, false, false, None).to_input(),
        ));
    }
    // Single-row list of InlineKeyboardButton
    if let Ok(row) = obj.extract::<Vec<InlineKeyboardButton>>() {
        return Ok(Some(InlineKeyboardMarkup::new(vec![row]).to_input()));
    }
    Err(PyTypeError::new_err(
        "reply_markup/buttons must be InlineKeyboardMarkup, InlineKeyboard, ReplyKeyboardMarkup, ReplyKeyboardRemove, ForceReply, or list of buttons",
    ))
}
