//! What the helper prints when it waits for an answer, and the app looks for.

use core::time::Duration;

pub const WAIT: Duration = Duration::from_secs(120);
pub const WAITING: &str = "The new system runs. Without an answer the previous one comes back.";
pub const QUESTION: &str = "Keep it?";
