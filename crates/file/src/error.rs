mod customised;
mod unreadable;

use std::io::{self, ErrorKind};
use std::path::PathBuf;

use drakeflake_exec::ExecError;
use drakeflake_plan::{Refusal, SyntaxError};
use drakeflake_render::{OptionName, PackageAttr};
use drakeflake_state::{Origin, Priority};
use drakeflake_validate::{ExpressionError, InputError};
use thiserror::Error;

pub use self::customised::CustomisedError;
pub use self::unreadable::UnreadableState;

#[derive(Debug, Error)]
pub enum FileError {
    #[error("{0}")]
    Input(#[from] InputError),
    #[error("{0}")]
    Expression(#[from] ExpressionError),
    #[error("{0}")]
    Syntax(#[from] SyntaxError<ExecError>),
    #[error("the priority \"{0}\" does not apply to this option")]
    PriorityNotApplicable(Priority),
    #[error("the host name is empty")]
    EmptyHost,
    #[error("{0} cannot be limited to one host")]
    HostScopeNotAllowed(OptionName),
    #[error("package {attr}: {source}")]
    Package {
        attr: PackageAttr,
        source: InputError,
    },
    /// A package or module whose source has no pinned revision.
    #[error("there is no pinned revision of {}", .0.label())]
    MissingSource(Origin),
    #[error(transparent)]
    Customised(#[from] CustomisedError),
    #[error("{name}: {source}")]
    Option { name: OptionName, source: Box<Self> },
    #[error("{0}")]
    Encode(#[source] serde_json::Error),
    #[error("the settings are too large to write ({0} bytes)")]
    StateTooLarge(usize),
    #[error(transparent)]
    State(UnreadableState),
    #[error("cannot write the settings: {0}")]
    Refused(#[from] Refusal),
    #[error("cannot write the settings: {0}")]
    Write(#[source] io::Error),
    #[error(
        "no permission to write, and the privileged helper (drakeflake-helper) is not installed"
    )]
    NoHelper,
    #[error(
        "no permission to write, and none of pkexec, run0 or the macOS administrator dialog is available"
    )]
    NoElevation,
    #[error("{0}")]
    Exec(#[from] ExecError),
    #[error("could not write the settings with administrator rights: {0}")]
    HelperRefused(String),
    #[error("the administrator dialog was dismissed, so nothing was written")]
    AuthenticationDismissed,
    #[error("could not write the settings with administrator rights: {0}")]
    NotAuthorized(String),
    #[error("could not write the settings with administrator rights: {0}")]
    HelperFailed(String),
    #[error("cannot create {dir}: {source}")]
    BackupDir { dir: PathBuf, source: io::Error },
    #[error("cannot back up {path}: {source}")]
    Backup { path: PathBuf, source: io::Error },
    #[error("cannot read {path}: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("The flake is not a local directory. Choose an output file in Settings")]
    NoLocalFlake,
    #[error("The output path \"{0}\" must be absolute")]
    OutputNotAbsolute(String),
    #[error("The output path \"{0}\" must be a .nix file or an existing directory")]
    OutputNotNix(String),
    #[error("the output path has no directory")]
    NoOutputDirectory,
    #[error("{0}")]
    Git(String),
}

impl FileError {
    #[must_use = "only inspects the error"]
    pub fn is_permission_denied(&self) -> bool {
        match self {
            Self::Write(source) => source.kind() == ErrorKind::PermissionDenied,
            Self::Refused(refusal) => refusal.io_kind() == Some(ErrorKind::PermissionDenied),
            Self::Input(_)
            | Self::Expression(_)
            | Self::Syntax(_)
            | Self::PriorityNotApplicable(_)
            | Self::EmptyHost
            | Self::HostScopeNotAllowed(_)
            | Self::Package { attr: _, source: _ }
            | Self::MissingSource(_)
            | Self::Customised(_)
            | Self::Option { name: _, source: _ }
            | Self::Encode(_)
            | Self::StateTooLarge(_)
            | Self::State(_)
            | Self::NoHelper
            | Self::NoElevation
            | Self::Exec(_)
            | Self::HelperRefused(_)
            | Self::AuthenticationDismissed
            | Self::NotAuthorized(_)
            | Self::HelperFailed(_)
            | Self::BackupDir { dir: _, source: _ }
            | Self::Backup { path: _, source: _ }
            | Self::Read { path: _, source: _ }
            | Self::NoLocalFlake
            | Self::OutputNotAbsolute(_)
            | Self::OutputNotNix(_)
            | Self::NoOutputDirectory
            | Self::Git(_) => false,
        }
    }

    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        matches!(self, Self::AuthenticationDismissed)
            || matches!(self, Self::Exec(error) if error.is_cancelled())
            || matches!(self, Self::Syntax(SyntaxError::Run(error)) if error.is_cancelled())
    }
}

#[cfg(test)]
mod tests;
