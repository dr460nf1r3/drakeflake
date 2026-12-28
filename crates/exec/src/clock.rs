use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds since the epoch.
#[must_use = "only reads the clock"]
pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_secs()).ok())
        .unwrap_or_default()
}
