//! Injectable clock abstraction for timestamps and periodic scheduling.
//!
//! Using a [`Clock`] trait instead of calling `SystemTime::now()` directly
//! makes core storage, retention cleanup, and tests deterministic.

use std::time::{SystemTime, UNIX_EPOCH};

/// Source of current wall-clock timestamps in Unix epoch milliseconds.
pub trait Clock: Send + Sync {
    /// Returns the current timestamp in milliseconds since the Unix epoch.
    fn now_millis(&self) -> i64;
}

/// Default production [`Clock`] backed by [`std::time::SystemTime`].
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    /// Reads the OS wall clock and converts it to milliseconds since `UNIX_EPOCH`.
    ///
    /// Falls back to `0` if the system clock is set earlier than the Unix epoch.
    fn now_millis(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }
}
