use crate::errors::{GramError, GramResult};
use crate::filters::{FilterExpr, FilterOutcome};
use crate::types::IncomingEvent;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::oneshot;

/// Kind of event a waiter is listening for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaiterKind {
    Message,
    CallbackQuery,
    MessageOrCallback,
    LoginToken,
}

/// Matching specification for `WaiterRegistry::wait_for`.
#[derive(Clone, Debug)]
pub struct WaiterSpec {
    pub chat_id: Option<i64>,
    pub user_id: Option<i64>,
    pub kind: WaiterKind,
    pub filter: Option<FilterExpr>,
    /// If true, a matched event is consumed exclusively and NOT forwarded to regular handlers.
    pub exclusive: bool,
}

struct WaiterEntry {
    id: u64,
    spec: WaiterSpec,
    tx: oneshot::Sender<IncomingEvent>,
}

/// Rust-native `oneshot`-backed waiter registry powering `client.wait_for()` and `client.ask()`
/// with zero Python monkey-patching and automatic RAII cleanup on timeout or cancellation.
#[derive(Default)]
pub struct WaiterRegistry {
    next_id: AtomicU64,
    entries: Mutex<Vec<WaiterEntry>>,
}

struct WaiterGuard<'a> {
    registry: &'a WaiterRegistry,
    id: u64,
}

impl Drop for WaiterGuard<'_> {
    fn drop(&mut self) {
        let mut list = self.registry.entries.lock().unwrap_or_else(|e| e.into_inner());
        list.retain(|e| e.id != self.id);
    }
}

impl WaiterRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a waiter and awaits the first matching event up to `timeout`.
    pub async fn wait_for(
        &self,
        spec: WaiterSpec,
        timeout: Duration,
    ) -> GramResult<IncomingEvent> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let (tx, rx) = oneshot::channel();
        {
            let mut list = self.entries.lock().unwrap_or_else(|e| e.into_inner());
            list.push(WaiterEntry { id, spec, tx });
        }
        let _guard = WaiterGuard { registry: self, id };

        match tokio::time::timeout(timeout, rx).await {
            Ok(Ok(ev)) => Ok(ev),
            Ok(Err(_)) => Err(GramError::Connection(
                "waiter channel closed before receiving an event".to_string(),
            )),
            Err(_) => Err(GramError::Timeout(format!(
                "timed out after {}s waiting for response",
                timeout.as_secs()
            ))),
        }
    }

    /// Checks an incoming event against all active waiters.
    /// Returns `true` if the event was consumed exclusively and should NOT be dispatched to regular handlers.
    pub fn intercept(
        &self,
        event: &IncomingEvent,
        self_id: i64,
        self_username: Option<&str>,
    ) -> bool {
        let mut list = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if list.is_empty() {
            return false;
        }

        let mut consumed_exclusively = false;
        let mut i = 0;
        while i < list.len() {
            if matches_spec(&list[i].spec, event, self_id, self_username) {
                let entry = list.remove(i);
                let exclusive = entry.spec.exclusive;
                let _ = entry.tx.send(event.clone());
                if exclusive {
                    consumed_exclusively = true;
                    break;
                }
            } else {
                i += 1;
            }
        }
        consumed_exclusively
    }

    pub fn len(&self) -> usize {
        self.entries.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn matches_spec(
    spec: &WaiterSpec,
    event: &IncomingEvent,
    self_id: i64,
    self_username: Option<&str>,
) -> bool {
    match (spec.kind, event) {
        (WaiterKind::LoginToken, IncomingEvent::LoginToken) => true,
        (WaiterKind::Message | WaiterKind::MessageOrCallback, IncomingEvent::Message(m)) => {
            if let Some(cid) = spec.chat_id {
                if m.chat_id != cid {
                    return false;
                }
            }
            if let Some(uid) = spec.user_id {
                if m.sender_id != uid {
                    return false;
                }
            }
            if let Some(f) = &spec.filter {
                let mut cloned = m.clone();
                matches!(
                    f.eval_message(&mut cloned, self_id, self_username),
                    FilterOutcome::Matched
                )
            } else {
                true
            }
        }
        (WaiterKind::CallbackQuery | WaiterKind::MessageOrCallback, IncomingEvent::CallbackQuery(cb)) => {
            if let Some(cid) = spec.chat_id {
                if cb.chat_id != cid {
                    return false;
                }
            }
            if let Some(uid) = spec.user_id {
                if cb.user_id != uid {
                    return false;
                }
            }
            if let Some(f) = &spec.filter {
                matches!(f.eval_callback(cb, self_id), FilterOutcome::Matched)
            } else {
                true
            }
        }
        _ => false,
    }
}
