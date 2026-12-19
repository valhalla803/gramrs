use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use gramrs_mtproto::{FilterExpr, FilterOutcome, IncomingEvent, TelegramClient};
use pyo3::prelude::*;

use crate::errors::{ContinuePropagation, StopPropagation};
use crate::filters::eval_custom_filter;
use crate::types::{
    CallbackQuery, ChatJoinRequest, ChatMemberUpdated, DeletedMessages, InlineQuery, Message,
    MessageReaction, Poll, StoppedMessageGeneration,
};
use crate::v3_types::{
    BusinessConnection, ChatBoost, ChosenInlineResult, DeletedBusinessMessages, PreCheckoutQuery,
    ShippingQuery, Story,
};

/// Event category routed by the Rust `Dispatcher`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventKind {
    Message,
    EditedMessage,
    DeletedMessages,
    CallbackQuery,
    InlineQuery,
    ChatMemberUpdated,
    ChatJoinRequest,
    MessageReaction,
    Poll,
    Raw,
    PreCheckoutQuery,
    ShippingQuery,
    BusinessConnection,
    BusinessMessage,
    EditedBusinessMessage,
    DeletedBusinessMessages,
    Story,
    ChatBoost,
    ChosenInlineResult,
    StoppedMessageGeneration,
    MessageReactionCount,
    Connect,
    Disconnect,
}

pub struct HandlerEntry {
    pub kind: EventKind,
    pub filter: Option<FilterExpr>,
    pub callback: Py<PyAny>,
    /// True if callback accepts `(client, event)`; false if it accepts `(event,)` only.
    pub takes_client: bool,
}

/// Native Rust event dispatcher organized by ordered priority groups (`BTreeMap<i32, Vec<HandlerEntry>>`).
/// Evaluates native Rust filters off-GIL before constructing Python event objects, and supports
/// both Pyrogram `(client, event)` and Telethon `(event,)` handler signatures plus
/// `StopPropagation` / `ContinuePropagation`.
#[derive(Default)]
pub struct Dispatcher {
    groups: Mutex<BTreeMap<i32, Vec<HandlerEntry>>>,
}

impl Dispatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_handler(
        &self,
        py: Python<'_>,
        kind: EventKind,
        filter: Option<FilterExpr>,
        callback: Py<PyAny>,
        group: i32,
    ) {
        let takes_client = detect_takes_client(py, callback.bind(py));
        let mut map = self.groups.lock().unwrap_or_else(|e| e.into_inner());
        map.entry(group).or_default().push(HandlerEntry {
            kind,
            filter,
            callback,
            takes_client,
        });
    }

    pub fn remove_handler(&self, py: Python<'_>, callback: &Bound<'_, PyAny>, group: i32) -> bool {
        let mut map = self.groups.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(vec) = map.get_mut(&group) {
            let before = vec.len();
            vec.retain(|h| !h.callback.bind(py).is(callback));
            return vec.len() < before;
        }
        false
    }

    /// Returns all registered lifecycle callbacks for `EventKind::Connect` or `EventKind::Disconnect`
    /// in priority group order.
    pub fn lifecycle_handlers(&self, py: Python<'_>, kind: EventKind) -> Vec<(Py<PyAny>, bool)> {
        let map = self.groups.lock().unwrap_or_else(|e| e.into_inner());
        let mut out = Vec::new();
        for entries in map.values() {
            for e in entries {
                if e.kind == kind {
                    out.push((e.callback.clone_ref(py), e.takes_client));
                }
            }
        }
        out
    }

    /// Dispatches a single `IncomingEvent` across all registered handler groups.
    /// Returns a list of `(callback, event_obj, takes_client)` coroutines/callables to invoke
    /// in Python's asyncio event loop (grouped by priority order).
    pub fn match_event(
        &self,
        py: Python<'_>,
        client_py: &Bound<'_, PyAny>,
        client_arc: &Arc<TelegramClient>,
        event: IncomingEvent,
    ) -> PyResult<Vec<(Py<PyAny>, Py<PyAny>, bool)>> {
        let kind = match &event {
            IncomingEvent::Message(_) => EventKind::Message,
            IncomingEvent::EditedMessage(_) => EventKind::EditedMessage,
            IncomingEvent::DeletedMessages { .. } => EventKind::DeletedMessages,
            IncomingEvent::CallbackQuery(_) => EventKind::CallbackQuery,
            IncomingEvent::InlineQuery(_) => EventKind::InlineQuery,
            IncomingEvent::ChatMemberUpdated(_) => EventKind::ChatMemberUpdated,
            IncomingEvent::ChatJoinRequest(_) => EventKind::ChatJoinRequest,
            IncomingEvent::MessageReaction(_) => EventKind::MessageReaction,
            IncomingEvent::Poll(_) => EventKind::Poll,
            IncomingEvent::Raw { .. } => EventKind::Raw,
            IncomingEvent::PreCheckoutQuery(_) => EventKind::PreCheckoutQuery,
            IncomingEvent::ShippingQuery(_) => EventKind::ShippingQuery,
            IncomingEvent::BusinessConnection(_) => EventKind::BusinessConnection,
            IncomingEvent::BusinessMessage(_) => EventKind::BusinessMessage,
            IncomingEvent::EditedBusinessMessage(_) => EventKind::EditedBusinessMessage,
            IncomingEvent::DeletedBusinessMessages(_) => EventKind::DeletedBusinessMessages,
            IncomingEvent::Story(_) => EventKind::Story,
            IncomingEvent::ChatBoost(_) => EventKind::ChatBoost,
            IncomingEvent::ChosenInlineResult(_) => EventKind::ChosenInlineResult,
            IncomingEvent::StoppedMessageGeneration(_) => EventKind::StoppedMessageGeneration,
            _ => return Ok(Vec::new()),
        };

        let self_id = client_arc.self_id();
        let self_username = client_arc.self_username();

        let snapshot: Vec<Vec<(Option<FilterExpr>, Py<PyAny>, bool)>> = {
            let map = self.groups.lock().unwrap_or_else(|e| e.into_inner());
            map.values()
                .map(|entries| {
                    entries
                        .iter()
                        .filter(|e| e.kind == kind)
                        .map(|e| (e.filter.clone(), e.callback.clone_ref(py), e.takes_client))
                        .collect::<Vec<_>>()
                })
                .filter(|g| !g.is_empty())
                .collect()
        };

        if snapshot.is_empty() {
            return Ok(Vec::new());
        }

        let mut matched: Vec<(Py<PyAny>, Py<PyAny>, bool)> = Vec::new();

        for group_entries in snapshot {
            for (filter_opt, cb, takes_client) in group_entries {
                match &event {
                    IncomingEvent::Message(m)
                    | IncomingEvent::EditedMessage(m)
                    | IncomingEvent::BusinessMessage(m)
                    | IncomingEvent::EditedBusinessMessage(m) => {
                        let mut msg_clone = m.clone();
                        let outcome = match &filter_opt {
                            Some(f) => f.eval_message(
                                &mut msg_clone,
                                self_id,
                                self_username.as_deref(),
                            ),
                            None => FilterOutcome::Matched,
                        };
                        match outcome {
                            FilterOutcome::NotMatched => continue,
                            FilterOutcome::Matched => {
                                let py_msg = Py::new(
                                    py,
                                    Message::from_core(msg_clone, Arc::clone(client_arc)),
                                )?
                                .into_any();
                                matched.push((cb, py_msg, takes_client));
                                break; // first matching handler per group (Pyrogram semantics)
                            }
                            FilterOutcome::NeedsCustom(custom_ids) => {
                                let text_for_re = msg_clone.text.clone();
                                let py_msg = Py::new(
                                    py,
                                    Message::from_core(msg_clone, Arc::clone(client_arc)),
                                )?
                                .into_any();
                                let mut ok = true;
                                for cid in custom_ids {
                                    if !eval_custom_filter(
                                        py,
                                        cid,
                                        client_py,
                                        py_msg.bind(py),
                                        &text_for_re,
                                    )? {
                                        ok = false;
                                        break;
                                    }
                                }
                                if ok {
                                    matched.push((cb, py_msg, takes_client));
                                    break;
                                }
                            }
                        }
                    }
                    IncomingEvent::CallbackQuery(cq) => {
                        let outcome = match &filter_opt {
                            Some(f) => f.eval_callback(cq, self_id),
                            None => FilterOutcome::Matched,
                        };
                        match outcome {
                            FilterOutcome::NotMatched => continue,
                            FilterOutcome::Matched => {
                                let py_cq = Py::new(
                                    py,
                                    CallbackQuery::from_core(cq.clone(), Arc::clone(client_arc)),
                                )?
                                .into_any();
                                matched.push((cb, py_cq, takes_client));
                                break;
                            }
                            FilterOutcome::NeedsCustom(custom_ids) => {
                                let data_for_re = cq.data.clone();
                                let py_cq = Py::new(
                                    py,
                                    CallbackQuery::from_core(cq.clone(), Arc::clone(client_arc)),
                                )?
                                .into_any();
                                let mut ok = true;
                                for cid in custom_ids {
                                    if !eval_custom_filter(
                                        py,
                                        cid,
                                        client_py,
                                        py_cq.bind(py),
                                        &data_for_re,
                                    )? {
                                        ok = false;
                                        break;
                                    }
                                }
                                if ok {
                                    matched.push((cb, py_cq, takes_client));
                                    break;
                                }
                            }
                        }
                    }
                    IncomingEvent::InlineQuery(iq) => {
                        let py_iq =
                            Py::new(py, InlineQuery::from_core(iq.clone(), Arc::clone(client_arc)))?
                                .into_any();
                        matched.push((cb, py_iq, takes_client));
                        break;
                    }
                    IncomingEvent::DeletedMessages {
                        chat_id,
                        message_ids,
                    } => {
                        let py_del = Py::new(
                            py,
                            DeletedMessages {
                                chat_id: *chat_id,
                                message_ids: message_ids.clone(),
                            },
                        )?
                        .into_any();
                        matched.push((cb, py_del, takes_client));
                        break;
                    }
                    IncomingEvent::ChatMemberUpdated(c) => {
                        let py_c =
                            Py::new(py, ChatMemberUpdated::from_core(c.clone()))?.into_any();
                        matched.push((cb, py_c, takes_client));
                        break;
                    }
                    IncomingEvent::ChatJoinRequest(j) => {
                        let py_j = Py::new(py, ChatJoinRequest::from_core(j.clone()))?.into_any();
                        matched.push((cb, py_j, takes_client));
                        break;
                    }
                    IncomingEvent::MessageReaction(r) => {
                        let py_r = Py::new(py, MessageReaction::from_core(r.clone()))?.into_any();
                        matched.push((cb, py_r, takes_client));
                        break;
                    }
                    IncomingEvent::Poll(p) => {
                        let py_p = Py::new(py, Poll::from_core(p.clone()))?.into_any();
                        matched.push((cb, py_p, takes_client));
                        break;
                    }
                    IncomingEvent::Raw { bytes, .. } => {
                        let py_raw = pyo3::types::PyBytes::new(py, bytes).unbind().into_any();
                        matched.push((cb, py_raw, takes_client));
                        break;
                    }
                    IncomingEvent::PreCheckoutQuery(q) => {
                        let py_q = Py::new(
                            py,
                            PreCheckoutQuery::from_core(q.clone(), Arc::clone(client_arc)),
                        )?
                        .into_any();
                        matched.push((cb, py_q, takes_client));
                        break;
                    }
                    IncomingEvent::ShippingQuery(q) => {
                        let py_q = Py::new(
                            py,
                            ShippingQuery::from_core(q.clone(), Arc::clone(client_arc)),
                        )?
                        .into_any();
                        matched.push((cb, py_q, takes_client));
                        break;
                    }
                    IncomingEvent::BusinessConnection(b) => {
                        let py_b = Py::new(py, BusinessConnection::from_core(b.clone()))?.into_any();
                        matched.push((cb, py_b, takes_client));
                        break;
                    }
                    IncomingEvent::DeletedBusinessMessages(d) => {
                        let py_d =
                            Py::new(py, DeletedBusinessMessages::from_core(d.clone()))?.into_any();
                        matched.push((cb, py_d, takes_client));
                        break;
                    }
                    IncomingEvent::Story(s) => {
                        let py_s = Py::new(py, Story::from_core(s.clone()))?.into_any();
                        matched.push((cb, py_s, takes_client));
                        break;
                    }
                    IncomingEvent::ChatBoost(b) => {
                        let py_b = Py::new(py, ChatBoost::from_core(b.clone()))?.into_any();
                        matched.push((cb, py_b, takes_client));
                        break;
                    }
                    IncomingEvent::ChosenInlineResult(c) => {
                        let py_c =
                            Py::new(py, ChosenInlineResult::from_core(c.clone()))?.into_any();
                        matched.push((cb, py_c, takes_client));
                        break;
                    }
                    IncomingEvent::StoppedMessageGeneration(s) => {
                        let py_stop = Py::new(
                            py,
                            StoppedMessageGeneration {
                                user_id: s.user_id,
                                chat_id: s.user_id,
                                draft_id: s.draft_id,
                                top_msg_id: s.top_msg_id,
                            },
                        )?
                        .into_any();
                        matched.push((cb, py_stop, takes_client));
                        break;
                    }
                    _ => {}
                }
            }
        }

        Ok(matched)
    }
}

/// Checks if a Python exception is `StopPropagation` or `ContinuePropagation`.
pub fn is_stop_propagation(py: Python<'_>, err: &PyErr) -> bool {
    err.is_instance_of::<StopPropagation>(py)
}

pub fn is_continue_propagation(py: Python<'_>, err: &PyErr) -> bool {
    err.is_instance_of::<ContinuePropagation>(py)
}

/// Inspects a Python callback's positional parameter count once at registration time.
/// Returns `true` for `(client, event)` (2+ params or `*args`), `false` for `(event,)` (1 param).
fn detect_takes_client(py: Python<'_>, cb: &Bound<'_, PyAny>) -> bool {
    let Ok(inspect) = py.import("inspect") else {
        return true;
    };
    let Ok(sig) = inspect.call_method1("signature", (cb,)) else {
        return true;
    };
    let Ok(params) = sig.getattr("parameters") else {
        return true;
    };
    let Ok(values) = params.call_method0("values") else {
        return true;
    };
    let mut positional = 0usize;
    if let Ok(iter) = values.try_iter() {
        for p in iter.flatten() {
            if let Ok(kind) = p.getattr("kind") {
                if let Ok(name) = kind.getattr("name").and_then(|n| n.extract::<String>()) {
                    match name.as_str() {
                        "VAR_POSITIONAL" => return true,
                        "POSITIONAL_ONLY" | "POSITIONAL_OR_KEYWORD" => positional += 1,
                        _ => {}
                    }
                }
            }
        }
    }
    positional != 1
}
