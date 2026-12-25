use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use drakeflake_closure::{Retention, generations_of};

/// Fewer are not worth a cleanup.
const MANY: usize = 10;

/// The defaults of the Cleanup page.
const RETENTION: Retention = Retention { keep: 5, days: 7 };

/// How many generations of `profile` a cleanup would delete, 0 when they are few.
#[must_use = "this only counts the links"]
pub fn old_generations(profile: &Path, now: SystemTime) -> usize {
    let now = now
        .duration_since(UNIX_EPOCH)
        .map_or(0, |age| age.as_secs());

    let old = RETENTION
        .doomed(profile, &generations_of(profile), now)
        .len();

    if old < MANY { 0 } else { old }
}

#[cfg(test)]
mod tests;
