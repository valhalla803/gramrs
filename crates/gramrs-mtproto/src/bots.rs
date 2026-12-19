use gramrs_tl::{enums, functions, types, Deserializable};

use crate::client::TelegramClient;
use crate::errors::{GramError, GramResult};
use crate::formatting::parse_text;
use crate::types::{BotCommandInfo, InlineResultArticleSpec, PeerRef, ReplyMarkupInput};

impl TelegramClient {
    /// Answers an incoming inline keyboard callback query (`messages.setBotCallbackAnswer`).
    pub async fn answer_callback_query(
        &self,
        query_id: i64,
        text: Option<&str>,
        show_alert: bool,
        url: Option<&str>,
        cache_time: i32,
    ) -> GramResult<bool> {
        self.invoke_typed(&functions::messages::SetBotCallbackAnswer {
            alert: show_alert,
            query_id,
            message: text.map(str::to_string),
            url: url.map(str::to_string),
            cache_time,
        })
        .await
    }

    /// Clicks an inline button as a userbot (`messages.getBotCallbackAnswer`).
    pub async fn request_callback_answer(
        &self,
        chat: &PeerRef,
        message_id: i32,
        callback_data: Vec<u8>,
    ) -> GramResult<Option<String>> {
        let peer = self.resolve_peer_ref(chat).await?;
        let resp = self
            .invoke_typed(&functions::messages::GetBotCallbackAnswer {
                game: false,
                peer,
                msg_id: message_id,
                data: Some(callback_data),
                password: None,
            })
            .await?;
        let enums::messages::BotCallbackAnswer::BotCallbackAnswer(ans) = resp;
        Ok(ans.message)
    }

    /// Answers an incoming inline query (`@bot query`) with article results.
    #[allow(clippy::too_many_arguments)]
    pub async fn answer_inline_query(
        &self,
        query_id: i64,
        results: Vec<InlineResultArticleSpec>,
        cache_time: i32,
        is_gallery: bool,
        is_personal: bool,
        next_offset: Option<String>,
        switch_pm_text: Option<String>,
        switch_pm_parameter: Option<String>,
    ) -> GramResult<bool> {
        let mut tl_results = Vec::with_capacity(results.len());
        for r in results {
            let thumb = r.thumb_url.map(|u| {
                enums::InputWebDocument::InputWebDocument(Box::new(types::InputWebDocument {
                    url: u,
                    size: 0,
                    mime_type: "image/jpeg".to_string(),
                    attributes: Vec::new(),
                }))
            });
            let send_message = if let Some(rich) = r.rich_message {
                let tl_rich = self
                    .resolve_rich_message_tl(&enums::InputPeer::InputPeerSelf, &rich)
                    .await?;
                enums::InputBotInlineMessage::InputBotInlineMessageRichMessage(Box::new(
                    types::InputBotInlineMessageRichMessage {
                        reply_markup: r.reply_markup.map(|m| m.into_tl()),
                        rich_message: tl_rich,
                    },
                ))
            } else {
                let mode = self.effective_parse_mode(r.parse_mode.as_deref());
                let (plain, entities) = parse_text(&r.message_text, mode.as_deref())
                    .map_err(GramError::InvalidArgument)?;
                enums::InputBotInlineMessage::InputBotInlineMessageText(Box::new(
                    types::InputBotInlineMessageText {
                        no_webpage: false,
                        invert_media: false,
                        message: plain,
                        entities,
                        reply_markup: r.reply_markup.map(|m| m.into_tl()),
                    },
                ))
            };
            tl_results.push(enums::InputBotInlineResult::InputBotInlineResult(Box::new(
                types::InputBotInlineResult {
                    id: r.id,
                    r#type: "article".to_string(),
                    title: Some(r.title),
                    description: r.description,
                    url: r.url,
                    thumb,
                    content: None,
                    send_message,
                },
            )));
        }

        let switch_pm = switch_pm_text.map(|text| {
            enums::InlineBotSwitchPM::InlineBotSwitchPM(Box::new(types::InlineBotSwitchPM {
                text,
                start_param: switch_pm_parameter.unwrap_or_default(),
            }))
        });

        self.invoke_typed(&functions::messages::SetInlineBotResults {
            gallery: is_gallery,
            private: is_personal,
            query_id,
            results: tl_results,
            cache_time,
            next_offset,
            switch_pm,
            switch_webview: None,
        })
        .await
    }

    /// Edits the text of a message sent via inline mode using its serialized `inline_message_id`.
    pub async fn edit_inline_text(
        &self,
        inline_message_id: &[u8],
        text: &str,
        parse_mode: Option<&str>,
        reply_markup: Option<ReplyMarkupInput>,
        disable_web_page_preview: bool,
    ) -> GramResult<bool> {
        let id = <enums::InputBotInlineMessageID as Deserializable>::from_bytes(inline_message_id)
            .map_err(|e| GramError::InvalidArgument(format!("invalid inline_message_id: {e}")))?;
        let mode = self.effective_parse_mode(parse_mode);
        let (plain, entities) =
            parse_text(text, mode.as_deref()).map_err(GramError::InvalidArgument)?;
        self.invoke_typed(&functions::messages::EditInlineBotMessage {
            no_webpage: disable_web_page_preview,
            invert_media: false,
            id,
            message: Some(plain),
            media: None,
            reply_markup: reply_markup.map(|m| m.into_tl()),
            entities,
            rich_message: None,
        })
        .await
    }

    /// Sets the bot's slash command menu (`bots.setBotCommands`).
    pub async fn set_bot_commands(
        &self,
        commands: Vec<BotCommandInfo>,
        lang_code: &str,
    ) -> GramResult<bool> {
        let tl_cmds: Vec<enums::BotCommand> = commands
            .into_iter()
            .map(|c| {
                enums::BotCommand::BotCommand(Box::new(types::BotCommand {
                    ephemeral: false,
                    command: c.command.trim_start_matches('/').to_string(),
                    description: c.description,
                }))
            })
            .collect();
        self.invoke_typed(&functions::bots::SetBotCommands {
            scope: enums::BotCommandScope::BotCommandScopeDefault,
            lang_code: lang_code.to_string(),
            commands: tl_cmds,
        })
        .await
    }

    /// Retrieves the bot's current slash command menu (`bots.getBotCommands`).
    pub async fn get_bot_commands(&self, lang_code: &str) -> GramResult<Vec<BotCommandInfo>> {
        let cmds = self
            .invoke_typed(&functions::bots::GetBotCommands {
                scope: enums::BotCommandScope::BotCommandScopeDefault,
                lang_code: lang_code.to_string(),
            })
            .await?;
        Ok(cmds
            .into_iter()
            .map(|c| {
                let enums::BotCommand::BotCommand(bc) = c;
                BotCommandInfo {
                    command: bc.command,
                    description: bc.description,
                }
            })
            .collect())
    }

    /// Resets/clears the bot's slash command menu (`bots.resetBotCommands`).
    pub async fn delete_bot_commands(&self, lang_code: &str) -> GramResult<bool> {
        self.invoke_typed(&functions::bots::ResetBotCommands {
            scope: enums::BotCommandScope::BotCommandScopeDefault,
            lang_code: lang_code.to_string(),
        })
        .await
    }

    /// Sets the chat menu button for a user (`"default"`, `"commands"`, or WebApp URL).
    pub async fn set_chat_menu_button(
        &self,
        user: Option<&PeerRef>,
        kind: &str,
        text: Option<&str>,
        web_app_url: Option<&str>,
    ) -> GramResult<bool> {
        let user_id = match user {
            Some(u) => self.resolve_input_user(u).await?,
            None => enums::InputUser::InputUserEmpty,
        };
        let button = match kind.trim().to_ascii_lowercase().as_str() {
            "commands" => enums::BotMenuButton::BotMenuButtonCommands,
            "web_app" | "webview" => {
                enums::BotMenuButton::BotMenuButton(Box::new(types::BotMenuButton {
                    text: text.unwrap_or("Open").to_string(),
                    url: web_app_url.unwrap_or("").to_string(),
                }))
            }
            _ => enums::BotMenuButton::BotMenuButtonDefault,
        };
        self.invoke_typed(&functions::bots::SetBotMenuButton { user_id, button })
            .await
    }

    /// Answers a Web App query (`messages.sendWebViewResultMessage`).
    pub async fn answer_web_app_query(
        &self,
        web_app_query_id: &str,
        result: InlineResultArticleSpec,
    ) -> GramResult<bool> {
        let mode = self.effective_parse_mode(result.parse_mode.as_deref());
        let (plain, entities) =
            parse_text(&result.message_text, mode.as_deref()).map_err(GramError::InvalidArgument)?;
        let tl_result = enums::InputBotInlineResult::InputBotInlineResult(Box::new(
            types::InputBotInlineResult {
                id: result.id,
                r#type: "article".to_string(),
                title: Some(result.title),
                description: result.description,
                url: result.url,
                thumb: None,
                content: None,
                send_message: enums::InputBotInlineMessage::InputBotInlineMessageText(Box::new(
                    types::InputBotInlineMessageText {
                        no_webpage: false,
                        invert_media: false,
                        message: plain,
                        entities,
                        reply_markup: result.reply_markup.map(|m| m.into_tl()),
                    },
                )),
            },
        ));
        let _ = self
            .invoke_typed(&functions::messages::SendWebViewResultMessage {
                bot_query_id: web_app_query_id.to_string(),
                result: tl_result,
            })
            .await?;
        Ok(true)
    }
}
