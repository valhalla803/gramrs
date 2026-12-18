use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::errors::{GramError, GramResult};

/// Default threshold (seconds) below which GramRs automatically sleeps on `FLOOD_WAIT_X`.
pub const DEFAULT_FLOOD_SLEEP_THRESHOLD: u64 = 60;

/// Coalesced FloodWait cooldown tracker shared across all concurrent tasks on a `TelegramClient`.
/// Prevents thundering-herd retries when multiple tasks hit `FLOOD_WAIT_X` for the same RPC/peer.
pub struct FloodController {
    cooldowns: Mutex<HashMap<(u32, Option<i64>), Instant>>,
    sleep_threshold: AtomicU64,
}

impl FloodController {
    pub fn new(sleep_threshold_secs: u64) -> Self {
        Self {
            cooldowns: Mutex::new(HashMap::new()),
            sleep_threshold: AtomicU64::new(sleep_threshold_secs),
        }
    }

    pub fn sleep_threshold(&self) -> u64 {
        self.sleep_threshold.load(Ordering::Relaxed)
    }

    pub fn set_sleep_threshold(&self, seconds: u64) {
        self.sleep_threshold.store(seconds, Ordering::Relaxed);
    }

    /// Checks whether `(constructor_id, peer_id)` has an active flood cooldown.
    /// If the remaining wait is `<= sleep_threshold`, sleeps until expiry; otherwise fails fast.
    pub async fn preflight_wait(
        &self,
        constructor_id: u32,
        peer_id: Option<i64>,
        method: &str,
    ) -> GramResult<()> {
        let now = Instant::now();
        let wait_dur = {
            let mut guard = self.cooldowns.lock().unwrap_or_else(|e| e.into_inner());
            let key = (constructor_id, peer_id);
            match guard.get(&key).copied() {
                Some(until) if until > now => Some(until - now),
                Some(_) => {
                    guard.remove(&key);
                    None
                }
                None => None,
            }
        };

        if let Some(dur) = wait_dur {
            let secs = dur.as_secs().max(1);
            if secs <= self.sleep_threshold() {
                tokio::time::sleep(dur).await;
            } else {
                return Err(GramError::FloodWait {
                    seconds: secs,
                    method: method.to_string(),
                });
            }
        }

        Ok(())
    }

    /// Records a server-reported `FLOOD_WAIT_X` cooldown (with 500ms safety jitter).
    /// Returns `Some(Duration)` if caller should sleep and retry, or `None` if it exceeds threshold.
    pub fn record_and_decide(
        &self,
        constructor_id: u32,
        peer_id: Option<i64>,
        seconds: u64,
    ) -> Option<Duration> {
        let dur = Duration::from_secs(seconds.max(1)) + Duration::from_millis(500);
        let until = Instant::now() + dur;
        {
            let mut guard = self.cooldowns.lock().unwrap_or_else(|e| e.into_inner());
            let entry = guard.entry((constructor_id, peer_id)).or_insert(until);
            if until > *entry {
                *entry = until;
            }
        }
        if seconds <= self.sleep_threshold() {
            Some(dur)
        } else {
            None
        }
    }
}

impl Default for FloodController {
    fn default() -> Self {
        Self::new(DEFAULT_FLOOD_SLEEP_THRESHOLD)
    }
}
