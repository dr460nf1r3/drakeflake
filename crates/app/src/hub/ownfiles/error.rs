use core::error::Error;
use core::fmt;

use drakeflake_edit::EditError;
use drakeflake_flake::FlakeError;
use drakeflake_render::PackageAttr;

use super::super::HubError;
use super::super::changeset::FileError;

#[derive(Debug)]
pub enum OwnFileError {
    File(FileError),
    NotImported(String),
    Edit(EditError),
    WrongType(String),
    CheckFailed(String),
    NotManaged,
    Unsaved,
    InSpecialisation,
    RelativePath,
    SetElsewhere(String),
    FlakeFile,
    Nothing(String),
    UnknownPackage(PackageAttr),
    RefusedPackage(PackageAttr),
    Flake(FlakeError),
    Other(Box<dyn Error + Send + Sync>),
    Managed,
    TakesOneValue(String),
    AlsoSetIn(String),
    NotImportedYet(String),
    At { place: String, error: Box<Self> },
}

impl OwnFileError {
    pub fn other(error: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        Self::Other(error.into())
    }

    pub fn several(files: impl Iterator<Item = String>) -> Self {
        Self::AlsoSetIn(files.collect::<Vec<_>>().join(", "))
    }

    pub fn at(place: &impl ToString, error: Self) -> Self {
        Self::At {
            place: place.to_string(),
            error: Box::new(error),
        }
    }

    pub fn is_cancelled(&self) -> bool {
        matches!(self, Self::Flake(error) if error.is_cancelled())
            || matches!(self, Self::File(error) if error.is_cancelled())
            || matches!(self, Self::At { place: _, error } if error.is_cancelled())
    }
}

impl fmt::Display for OwnFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => error.fmt(f),
            Self::NotImported(file) => write!(f, "The host does not import {file}."),
            Self::Edit(error) => error.fmt(f),
            Self::WrongType(wanted) => write!(f, "The value does not fit the type: {wanted}"),
            Self::CheckFailed(reason) => write!(f, "The value was not accepted: {reason}"),
            Self::NotManaged => f.write_str("The setting is not in the DrakeFlake file."),
            Self::Unsaved => {
                f.write_str("The setting has a staged change. Save or unstage it first.")
            }
            Self::InSpecialisation => {
                f.write_str("A specialisation sets this option too. Such a setting is not moved.")
            }
            Self::RelativePath => f.write_str(
                "The value holds a relative path, which would not lead to the same file from there.",
            ),
            Self::SetElsewhere(file) => write!(
                f,
                "{file} already sets this option, and it takes one value only. Remove the setting from the DrakeFlake file, then use “Change in This File…” on the page of the option."
            ),
            Self::FlakeFile => f.write_str("Settings in flake.nix are not removed."),
            Self::Nothing(reasons) => f.write_str(reasons),
            Self::UnknownPackage(attr) => write!(f, "The nixpkgs of the flake has no {attr}."),
            Self::RefusedPackage(attr) => write!(
                f,
                "nixpkgs refuses to build {attr}, for example because it is unfree or marked as broken. Allow it in your configuration first."
            ),
            Self::Flake(error) => error.fmt(f),
            Self::Other(error) => error.fmt(f),
            Self::Managed => f.write_str(
                "DrakeFlake manages this setting. Use “Move to My Files…” to put it into a file of yours.",
            ),
            Self::TakesOneValue(file) => write!(
                f,
                "{file} already sets this option, and it takes one value only. Change it there."
            ),
            Self::AlsoSetIn(files) => write!(
                f,
                "More than one file of yours sets this option: {files}"
            ),
            Self::NotImportedYet(file) => write!(
                f,
                "The host does not import {file} yet, so the setting would be lost. Add the import first."
            ),
            Self::At { place, error } => write!(f, "{place}: {error}"),
        }
    }
}

impl Error for OwnFileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::File(error) => error.source(),
            Self::Edit(error) => Some(error),
            Self::Flake(error) => Some(error),
            Self::Other(error) => Some(error.as_ref()),
            Self::At { place: _, error } => error.source(),
            Self::NotImported(_)
            | Self::WrongType(_)
            | Self::CheckFailed(_)
            | Self::NotManaged
            | Self::Unsaved
            | Self::InSpecialisation
            | Self::RelativePath
            | Self::SetElsewhere(_)
            | Self::FlakeFile
            | Self::Nothing(_)
            | Self::Managed
            | Self::TakesOneValue(_)
            | Self::AlsoSetIn(_)
            | Self::NotImportedYet(_)
            | Self::UnknownPackage(_)
            | Self::RefusedPackage(_) => None,
        }
    }
}

impl From<EditError> for OwnFileError {
    fn from(error: EditError) -> Self {
        Self::Edit(error)
    }
}

impl From<FlakeError> for OwnFileError {
    fn from(error: FlakeError) -> Self {
        Self::Flake(error)
    }
}

impl From<FileError> for OwnFileError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

impl From<HubError> for OwnFileError {
    fn from(error: HubError) -> Self {
        Self::File(error.into())
    }
}

/// Why something cannot be done. Empty when it can.
pub fn refusal<T>(result: Result<T, OwnFileError>) -> String {
    result
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default()
}
