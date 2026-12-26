use core::fmt;
use core::time::Duration;
use std::io::ErrorKind;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecError {
    Cancelled(Option<String>),
    TimedOut {
        program: String,
        after: Duration,
    },
    Spawn {
        program: String,
        cause: OsCause,
    },
    Wait {
        program: String,
        cause: OsCause,
    },
    NotADirectory {
        program: String,
        dir: PathBuf,
    },
    /// Built by the `testing` runner and by tests, never by `SystemRunner`.
    Failed(String),
    OutputTooLarge {
        program: String,
        limit: usize,
    },
}

/// The kind and the OS error number of an `io::Error`, which itself is neither `Clone` nor `Eq`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OsCause {
    pub kind: ErrorKind,
    pub code: Option<i32>,
}

impl From<&std::io::Error> for OsCause {
    fn from(error: &std::io::Error) -> Self {
        Self {
            kind: error.kind(),
            code: error.raw_os_error(),
        }
    }
}

impl fmt::Display for OsCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(code) => std::io::Error::from_raw_os_error(code).fmt(f),
            None => self.kind.fmt(f),
        }
    }
}

impl ExecError {
    #[must_use = "only builds the error"]
    pub(crate) fn spawn(program: &str, error: &std::io::Error) -> Self {
        Self::Spawn {
            program: program.to_owned(),
            cause: error.into(),
        }
    }

    #[must_use = "only builds the error"]
    pub(crate) fn wait(program: &str, error: &std::io::Error) -> Self {
        Self::Wait {
            program: program.to_owned(),
            cause: error.into(),
        }
    }

    #[must_use = "only reads the kind"]
    pub const fn io_kind(&self) -> Option<ErrorKind> {
        match self {
            Self::Spawn { cause, program: _ } | Self::Wait { cause, program: _ } => {
                Some(cause.kind)
            }
            Self::Cancelled(_)
            | Self::Failed(_)
            | Self::TimedOut {
                program: _,
                after: _,
            }
            | Self::NotADirectory { program: _, dir: _ }
            | Self::OutputTooLarge {
                program: _,
                limit: _,
            } => None,
        }
    }
    #[must_use = "only checks the variant"]
    pub const fn is_cancelled(&self) -> bool {
        matches!(self, Self::Cancelled(_))
    }

    /// Whoever cancels a program knows that it has no answer.
    #[must_use = "only checks the variant"]
    pub const fn log_level(&self) -> log::Level {
        if self.is_cancelled() {
            log::Level::Debug
        } else {
            log::Level::Warn
        }
    }

    #[must_use = "only checks the variant"]
    pub const fn is_timeout(&self) -> bool {
        matches!(
            self,
            Self::TimedOut {
                program: _,
                after: _,
            }
        )
    }
}

impl fmt::Display for ExecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled(None) => f.write_str("cancelled"),
            Self::Cancelled(Some(program)) => write!(f, "{program} was cancelled"),
            Self::TimedOut { program, after } => {
                write!(f, "{program} timed out after {}s", after.as_secs())
            }
            Self::Spawn { program, cause } => write!(f, "cannot run {program}: {cause}"),
            Self::Wait { program, cause } => write!(f, "waiting for {program} failed: {cause}"),
            Self::NotADirectory { program, dir } => {
                write!(
                    f,
                    "cannot run {program}: {} is not a directory",
                    dir.display()
                )
            }
            Self::Failed(message) => f.write_str(message),
            Self::OutputTooLarge { program, limit } => {
                write!(f, "{program} printed more than the {limit} byte limit")
            }
        }
    }
}

impl core::error::Error for ExecError {}

#[cfg(test)]
mod tests;
