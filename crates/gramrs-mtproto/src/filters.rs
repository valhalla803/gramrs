use crate::types::{IncomingCallbackQuery, IncomingMessage};
use std::collections::HashSet;
use std::sync::Arc;

/// Outcome of evaluating a Rust-native `FilterExpr` off-GIL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilterOutcome {
    Matched,
    NotMatched,
    /// Native short-circuiting did not decide the result; Python must evaluate custom/regex filter IDs.
    NeedsCustom(Vec<u64>),
}

/// Composable Rust-native filter AST evaluated completely off-GIL before constructing Python objects.
#[derive(Clone, Debug)]
pub enum FilterExpr {
    All,
    Me,
    Incoming,
    Outgoing,
    Text,
    Caption,
    Media,
    /// Matches a specific media kind (`"photo"`, `"video"`, `"document"`, `"audio"`, `"voice"`, `"video_note"`, `"animation"`, `"sticker"`, `"poll"`, `"dice"`, `"location"`, `"contact"`).
    MediaKind(String),
    Private,
    Group,
    Channel,
    Forum,
    Topic,
    Reply,
    Forwarded,
    Mentioned,
    Service,
    ChatIds(HashSet<i64>),
    UserIds(HashSet<i64>),
    Command {
        commands: HashSet<String>,
        prefixes: Vec<String>,
        case_sensitive: bool,
    },
    CallbackDataExact(String),
    CallbackDataPrefix(String),
    And(Arc<FilterExpr>, Arc<FilterExpr>),
    Or(Arc<FilterExpr>, Arc<FilterExpr>),
    Not(Arc<FilterExpr>),
    /// Opaque handle to a Python-side custom callable or compiled `re.Pattern` evaluated only when reached.
    Custom(u64),
}

impl FilterExpr {
    pub fn and(a: FilterExpr, b: FilterExpr) -> FilterExpr {
        FilterExpr::And(Arc::new(a), Arc::new(b))
    }

    pub fn or(a: FilterExpr, b: FilterExpr) -> FilterExpr {
        FilterExpr::Or(Arc::new(a), Arc::new(b))
    }

    pub fn invert(a: FilterExpr) -> FilterExpr {
        FilterExpr::Not(Arc::new(a))
    }

    /// Evaluates this filter against an incoming message.
    /// When a `Command` node matches, populates `msg.command` and `msg.args` in-place.
    pub fn eval_message(
        &self,
        msg: &mut IncomingMessage,
        self_id: i64,
        self_username: Option<&str>,
    ) -> FilterOutcome {
        match self {
            FilterExpr::All => FilterOutcome::Matched,
            FilterExpr::Me => bool_outcome(self_id != 0 && msg.sender_id == self_id),
            FilterExpr::Incoming => bool_outcome(!msg.outgoing),
            FilterExpr::Outgoing => bool_outcome(msg.outgoing),
            FilterExpr::Text => bool_outcome(msg.media.is_none() && !msg.text.is_empty()),
            FilterExpr::Caption => bool_outcome(msg.media.is_some() && !msg.text.is_empty()),
            FilterExpr::Media => bool_outcome(msg.media.is_some()),
            FilterExpr::MediaKind(kind) => {
                if kind == "poll" {
                    return bool_outcome(msg.poll.is_some());
                }
                bool_outcome(
                    msg.media
                        .as_ref()
                        .is_some_and(|m| m.kind.eq_ignore_ascii_case(kind)),
                )
            }
            FilterExpr::Private => bool_outcome(msg.chat_type == "private"),
            FilterExpr::Group => {
                bool_outcome(matches!(msg.chat_type.as_str(), "group" | "supergroup" | "forum"))
            }
            FilterExpr::Channel => bool_outcome(msg.chat_type == "channel"),
            FilterExpr::Forum => bool_outcome(msg.chat_type == "forum"),
            FilterExpr::Topic => bool_outcome(msg.message_thread_id.is_some()),
            FilterExpr::Reply => bool_outcome(msg.reply_to_message_id.is_some()),
            FilterExpr::Forwarded => bool_outcome(msg.forward_from_id.is_some()),
            FilterExpr::Mentioned => bool_outcome(msg.mentioned),
            FilterExpr::Service => bool_outcome(msg.is_service),
            FilterExpr::ChatIds(ids) => bool_outcome(ids.contains(&msg.chat_id)),
            FilterExpr::UserIds(ids) => bool_outcome(ids.contains(&msg.sender_id)),
            FilterExpr::Command {
                commands,
                prefixes,
                case_sensitive,
            } => {
                if let Some((cmd, args)) =
                    match_command(&msg.text, commands, prefixes, *case_sensitive, self_username)
                {
                    msg.command = Some(cmd);
                    msg.args = args;
                    FilterOutcome::Matched
                } else {
                    FilterOutcome::NotMatched
                }
            }
            FilterExpr::CallbackDataExact(_) | FilterExpr::CallbackDataPrefix(_) => {
                FilterOutcome::NotMatched
            }
            FilterExpr::And(a, b) => match a.eval_message(msg, self_id, self_username) {
                FilterOutcome::NotMatched => FilterOutcome::NotMatched,
                FilterOutcome::Matched => b.eval_message(msg, self_id, self_username),
                FilterOutcome::NeedsCustom(mut ids) => {
                    match b.eval_message(msg, self_id, self_username) {
                        FilterOutcome::NotMatched => FilterOutcome::NotMatched,
                        FilterOutcome::Matched => FilterOutcome::NeedsCustom(ids),
                        FilterOutcome::NeedsCustom(more) => {
                            ids.extend(more);
                            FilterOutcome::NeedsCustom(ids)
                        }
                    }
                }
            },
            FilterExpr::Or(a, b) => match a.eval_message(msg, self_id, self_username) {
                FilterOutcome::Matched => FilterOutcome::Matched,
                FilterOutcome::NotMatched => b.eval_message(msg, self_id, self_username),
                FilterOutcome::NeedsCustom(mut ids) => {
                    match b.eval_message(msg, self_id, self_username) {
                        FilterOutcome::Matched => FilterOutcome::Matched,
                        FilterOutcome::NotMatched => FilterOutcome::NeedsCustom(ids),
                        FilterOutcome::NeedsCustom(more) => {
                            ids.extend(more);
                            FilterOutcome::NeedsCustom(ids)
                        }
                    }
                }
            },
            FilterExpr::Not(inner) => match inner.eval_message(msg, self_id, self_username) {
                FilterOutcome::Matched => FilterOutcome::NotMatched,
                FilterOutcome::NotMatched => FilterOutcome::Matched,
                FilterOutcome::NeedsCustom(ids) => FilterOutcome::NeedsCustom(ids),
            },
            FilterExpr::Custom(id) => FilterOutcome::NeedsCustom(vec![*id]),
        }
    }

    /// Evaluates this filter against an incoming callback query.
    pub fn eval_callback(&self, cb: &IncomingCallbackQuery, self_id: i64) -> FilterOutcome {
        match self {
            FilterExpr::All => FilterOutcome::Matched,
            FilterExpr::Me => bool_outcome(self_id != 0 && cb.user_id == self_id),
            FilterExpr::Private => bool_outcome(cb.chat_type == "private"),
            FilterExpr::Group => {
                bool_outcome(matches!(cb.chat_type.as_str(), "group" | "supergroup" | "forum"))
            }
            FilterExpr::Channel => bool_outcome(cb.chat_type == "channel"),
            FilterExpr::ChatIds(ids) => bool_outcome(ids.contains(&cb.chat_id)),
            FilterExpr::UserIds(ids) => bool_outcome(ids.contains(&cb.user_id)),
            FilterExpr::CallbackDataExact(expected) => bool_outcome(cb.data == *expected),
            FilterExpr::CallbackDataPrefix(prefix) => bool_outcome(cb.data.starts_with(prefix)),
            FilterExpr::And(a, b) => match a.eval_callback(cb, self_id) {
                FilterOutcome::NotMatched => FilterOutcome::NotMatched,
                FilterOutcome::Matched => b.eval_callback(cb, self_id),
                FilterOutcome::NeedsCustom(mut ids) => match b.eval_callback(cb, self_id) {
                    FilterOutcome::NotMatched => FilterOutcome::NotMatched,
                    FilterOutcome::Matched => FilterOutcome::NeedsCustom(ids),
                    FilterOutcome::NeedsCustom(more) => {
                        ids.extend(more);
                        FilterOutcome::NeedsCustom(ids)
                    }
                },
            },
            FilterExpr::Or(a, b) => match a.eval_callback(cb, self_id) {
                FilterOutcome::Matched => FilterOutcome::Matched,
                FilterOutcome::NotMatched => b.eval_callback(cb, self_id),
                FilterOutcome::NeedsCustom(mut ids) => match b.eval_callback(cb, self_id) {
                    FilterOutcome::Matched => FilterOutcome::Matched,
                    FilterOutcome::NotMatched => FilterOutcome::NeedsCustom(ids),
                    FilterOutcome::NeedsCustom(more) => {
                        ids.extend(more);
                        FilterOutcome::NeedsCustom(ids)
                    }
                },
            },
            FilterExpr::Not(inner) => match inner.eval_callback(cb, self_id) {
                FilterOutcome::Matched => FilterOutcome::NotMatched,
                FilterOutcome::NotMatched => FilterOutcome::Matched,
                FilterOutcome::NeedsCustom(ids) => FilterOutcome::NeedsCustom(ids),
            },
            FilterExpr::Custom(id) => FilterOutcome::NeedsCustom(vec![*id]),
            _ => FilterOutcome::NotMatched,
        }
    }

    /// Returns true if this filter tree contains any `Custom` node that requires Python evaluation.
    pub fn has_custom(&self) -> bool {
        match self {
            FilterExpr::Custom(_) => true,
            FilterExpr::And(a, b) | FilterExpr::Or(a, b) => a.has_custom() || b.has_custom(),
            FilterExpr::Not(a) => a.has_custom(),
            _ => false,
        }
    }
}

#[inline]
fn bool_outcome(b: bool) -> FilterOutcome {
    if b {
        FilterOutcome::Matched
    } else {
        FilterOutcome::NotMatched
    }
}

/// Extracts `(command, args)` if `text` starts with one of `prefixes` followed by a command in `commands`.
/// Supports `@bot_username` suffixes (e.g. `/start@mybot arg1`).
pub fn match_command(
    text: &str,
    commands: &HashSet<String>,
    prefixes: &[String],
    case_sensitive: bool,
    self_username: Option<&str>,
) -> Option<(String, String)> {
    let trimmed = text.trim_start();
    if trimmed.is_empty() {
        return None;
    }

    let matched_prefix = prefixes.iter().find(|p| !p.is_empty() && trimmed.starts_with(p.as_str()))?;
    let after_prefix = &trimmed[matched_prefix.len()..];
    if after_prefix.is_empty() {
        return None;
    }

    let mut split = after_prefix.splitn(2, char::is_whitespace);
    let head = split.next().unwrap_or("");
    let args = split.next().unwrap_or("").trim().to_string();

    let (raw_cmd, mention) = match head.split_once('@') {
        Some((c, m)) => (c, Some(m)),
        None => (head, None),
    };

    if let (Some(m), Some(bot_user)) = (mention, self_username) {
        if !m.eq_ignore_ascii_case(bot_user) {
            return None;
        }
    }

    let lookup = if case_sensitive {
        raw_cmd.to_string()
    } else {
        raw_cmd.to_ascii_lowercase()
    };

    if commands.contains(&lookup) {
        Some((lookup, args))
    } else {
        None
    }
}
