//! The time as a program reads it: handed in by the caller, so the writer itself reads no clock.

/// The time in whole seconds since the Unix epoch, the unit a history row's `viewed` is stored in.
/// The one place a program asks the time, so a test passes a fixed one.
pub type Clock = std::sync::Arc<dyn Fn() -> u64 + Send + Sync>;

/// The wall clock in whole seconds since the epoch; a clock set before it reads as the epoch itself.
#[must_use]
pub fn system_clock() -> Clock {
    std::sync::Arc::new(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs())
    })
}
