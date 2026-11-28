//! The time, as a port: the domain and the use cases ask a `Clock`, so tests can fix it.

use time::OffsetDateTime;

/// Tells the time. The server uses `SystemClock`; tests use `FixedClock`.
pub trait Clock: Send + Sync {
    fn now(&self) -> OffsetDateTime;
}

/// The computer's clock, in UTC.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> OffsetDateTime {
        OffsetDateTime::now_utc()
    }
}

/// A clock that always says the same time: 2026-01-01 00:00 UTC unless told otherwise.
///
/// Example: `FixedClock(datetime!(2026-05-01 12:00 UTC)).now()` is that instant, every time.
pub struct FixedClock(pub OffsetDateTime);

impl Default for FixedClock {
    fn default() -> FixedClock {
        FixedClock(time::macros::datetime!(2026-01-01 00:00 UTC))
    }
}

impl Clock for FixedClock {
    fn now(&self) -> OffsetDateTime {
        self.0
    }
}

#[cfg(test)]
#[path = "clock_test.rs"]
mod tests;
