use core::fmt;
use std::io;
use std::path::PathBuf;

use drakeflake_exec::ExecError;
use drakeflake_file::{CustomisedError, FileError};
use drakeflake_flake::FlakeError;
use drakeflake_plan::ArgumentName;

use crate::patch::MAX_PATCH_BYTES;

#[derive(Debug)]
pub enum PatchError {
    Read(PathBuf, io::Error),
    TooLarge,
    NotText,
    NotAPatch,
    Address,
    /// Holds the last line `curl` printed.
    Download(String),
    Run(ExecError),
}

#[derive(Debug)]
pub enum TrialError {
    /// The argument is named when the package evaluates without it.
    Nix(Option<ArgumentName>, FlakeError),
    /// The package evaluates, but not the system that uses it everywhere.
    System(FlakeError),
    Render(FileError),
}

impl TrialError {
    #[must_use = "only reads the error"]
    pub const fn argument(&self) -> Option<&ArgumentName> {
        match self {
            Self::Nix(argument, _) => argument.as_ref(),
            Self::Render(FileError::Customised(CustomisedError::Argument { name, source: _ })) => {
                Some(name)
            }
            Self::System(_) | Self::Render(_) => None,
        }
    }

    #[must_use = "only checks the variant"]
    pub const fn is_cancelled(&self) -> bool {
        matches!(self, Self::Nix(_, error) | Self::System(error) if error.is_cancelled())
    }
}

impl fmt::Display for PatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(path, error) => write!(f, "Cannot read {}: {error}", path.display()),
            Self::TooLarge => write!(
                f,
                "A patch can have {} KiB at most.",
                MAX_PATCH_BYTES / 1024
            ),
            Self::NotText => f.write_str("The patch is not UTF-8 text."),
            Self::NotAPatch => f.write_str("This is not a patch. It changes no lines of a file."),
            Self::Address => f.write_str("Enter an address that starts with https://."),
            Self::Download(line) => write!(f, "The patch cannot be downloaded: {line}"),
            Self::Run(error) => error.fmt(f),
        }
    }
}

impl fmt::Display for TrialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nix(_, error) => f.write_str(&message(error)),
            Self::System(error) => {
                let reason = message(error);

                if reason.contains("infinite recursion encountered") {
                    f.write_str(
                        "The package cannot be used everywhere like this, because something it is now built with needs the package itself. Change it for this package only, or choose another value.",
                    )
                } else {
                    write!(
                        f,
                        "The package evaluates, but your system does not when it is used everywhere: {reason}"
                    )
                }
            }
            Self::Render(FileError::Customised(CustomisedError::Argument { name: _, source })) => {
                source.fmt(f)
            }
            Self::Render(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for PatchError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Read(_, error) => Some(error),
            Self::Run(error) => Some(error),
            Self::TooLarge
            | Self::NotText
            | Self::NotAPatch
            | Self::Address
            | Self::Download(_) => None,
        }
    }
}

impl core::error::Error for TrialError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Nix(_, error) | Self::System(error) => Some(error),
            Self::Render(error) => Some(error),
        }
    }
}

impl From<FileError> for TrialError {
    fn from(error: FileError) -> Self {
        Self::Render(error)
    }
}

/// Without the place, which is in an expression the user never sees.
fn message(error: &FlakeError) -> String {
    let text = error.to_string();
    let lines: Vec<&str> = text
        .lines()
        .take_while(|line| !line.starts_with("at «string»"))
        .collect();

    lines.join("\n").trim_start_matches("error: ").to_owned()
}
