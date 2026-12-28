use core::fmt;
use std::io;
use std::path::PathBuf;

use drakeflake_file::{CustomisedError, FileError};
use drakeflake_flake::FlakeError;
use drakeflake_pulls::GithubError;
use drakeflake_request::RequestError;
use drakeflake_state::{ArgumentName, BadSource, Repo, Tag};
use thiserror::Error;

use crate::patch::MAX_PATCH_BYTES;

#[derive(Debug, Error)]
pub enum PatchError {
    #[error("Cannot read {0}: {1}")]
    Read(PathBuf, #[source] io::Error),
    #[error("A patch can have {} KiB at most.", MAX_PATCH_BYTES / 1024)]
    TooLarge,
    #[error("The patch is not UTF-8 text.")]
    NotText,
    #[error("This is not a patch. It changes no lines of a file.")]
    NotAPatch,
    #[error("Enter an address that starts with https://.")]
    Address,
    #[error("{}", request_message("The patch cannot be downloaded", .0))]
    Request(#[source] RequestError),
    #[error("{0}")]
    Pull(#[source] GithubError),
    /// A pull request of nixpkgs changes the recipe and not the source of the program.
    #[error("nixpkgs #{0} changes how packages are built, not the source of this program.")]
    Recipe(u32),
}

#[derive(Debug, Error)]
pub enum SourceError {
    #[error("{0}")]
    Name(#[source] BadSource),
    #[error("The tag {} has no version number.", .0.as_str())]
    NoVersion(Tag),
    #[error("{}", request_message("The tags cannot be read", .0))]
    Tags(#[source] RequestError),
    #[error("{0} has no tag with a version.")]
    NoVersions(Repo),
    #[error("The source cannot be downloaded: {0}")]
    Fetch(#[source] FlakeError),
}

#[derive(Debug)]
pub enum TrialError {
    /// The argument is named when the package evaluates without it.
    Nix(Option<ArgumentName>, FlakeError),
    /// The package evaluates, but not the system that uses it everywhere.
    System(FlakeError),
    /// The package evaluates, but its source is not the one the hash names.
    Source(FlakeError),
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
            Self::System(_) | Self::Source(_) | Self::Render(_) => None,
        }
    }

    #[must_use = "only checks the variant"]
    pub const fn is_cancelled(&self) -> bool {
        matches!(self, Self::Nix(_, error) | Self::System(error) | Self::Source(error) if error.is_cancelled())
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
            Self::Source(error) => write!(f, "The source cannot be downloaded: {}", message(error)),
            Self::Render(FileError::Customised(CustomisedError::Argument { name: _, source })) => {
                source.fmt(f)
            }
            Self::Render(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for TrialError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Nix(_, error) | Self::System(error) | Self::Source(error) => Some(error),
            Self::Render(error) => Some(error),
        }
    }
}

impl From<FileError> for TrialError {
    fn from(error: FileError) -> Self {
        Self::Render(error)
    }
}

fn request_message(what: &str, error: &RequestError) -> String {
    if let RequestError::Run(error) = error {
        error.to_string()
    } else {
        format!("{what}: {error}")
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
