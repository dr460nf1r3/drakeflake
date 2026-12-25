mod cancel;
mod context;
mod error;
mod process;
mod runner;
#[cfg(feature = "testing")]
pub mod testing;

pub use cancel::CancelToken;
pub use context::Context;
pub use error::{ExecError, OsCause};
pub use process::{
    Captured, Invocation, LONG_TIMEOUT, LineSink, Lines, POLL_INTERVAL, SHORT_TIMEOUT, redact_urls,
    signal_group,
};

/// What a request starts with. `-q` comes first, so a ~/.curlrc cannot add a proxy login or follow redirects.
pub const CURL_ARGS: [&str; 6] = ["-q", "-sS", "--proto", "=https", "-A", "DrakeFlake"];
