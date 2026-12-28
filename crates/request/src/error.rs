use drakeflake_exec::{Captured, ExecError};
use thiserror::Error;

/// The exit code of curl for `--max-filesize`.
const CURL_TOO_LARGE: i32 = 63;
const UNREADABLE_REMOTE: &str = "fatal: Could not read from remote repository.";

#[derive(Debug, Error)]
pub enum RequestError {
    #[error("{0}")]
    Run(#[source] ExecError),
    /// The program gave up. Holds the line that names the cause.
    #[error("{0}")]
    Failed(String),
    /// Like `Failed`, for an answer over the limit of the request.
    #[error("{0}")]
    TooLarge(String),
}

impl RequestError {
    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        matches!(self, Self::Run(error) if error.is_cancelled())
    }
}

impl From<ExecError> for RequestError {
    fn from(error: ExecError) -> Self {
        let too_large = matches!(
            error,
            ExecError::OutputTooLarge {
                program: _,
                limit: _
            }
        );

        if too_large {
            Self::TooLarge(error.to_string())
        } else {
            Self::Run(error)
        }
    }
}

/// The output of a program that worked.
pub fn answered(
    result: Result<Captured, ExecError>,
    unexplained: &str,
) -> Result<Captured, RequestError> {
    let captured = result?;

    if captured.success() {
        return Ok(captured);
    }

    let line = cause(captured.stderr()).unwrap_or(unexplained).to_owned();

    Err(if captured.code() == Some(CURL_TOO_LARGE) {
        RequestError::TooLarge(line)
    } else {
        RequestError::Failed(line)
    })
}

/// Over ssh, git ends with general advice, and the cause is what the server or ssh printed before.
fn cause(stderr: &str) -> Option<&str> {
    match stderr.split_once(UNREADABLE_REMOTE) {
        Some((before, _)) => last_line(before).or(Some(UNREADABLE_REMOTE)),
        None => last_line(stderr),
    }
}

fn last_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).rfind(|line| !line.is_empty())
}
