use core::fmt;

use drakeflake_render::PackageAttr;
use drakeflake_state::ArgumentName;

use super::FileError;

#[derive(Debug)]
pub enum CustomisedError {
    Argument {
        name: ArgumentName,
        source: Box<FileError>,
    },
    OverlayOfSet(PackageAttr),
    /// An option that DrakeFlake manages replaces the overlay of these packages.
    OverlaysReplaced(Vec<PackageAttr>),
}

impl fmt::Display for CustomisedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Argument { name, source } => write!(f, "argument {name}: {source}"),
            Self::OverlayOfSet(attr) => write!(
                f,
                "{attr} is part of a package set, so it can only be customised as one package"
            ),
            Self::OverlaysReplaced(attrs) => {
                let names: Vec<&str> = attrs.iter().map(PackageAttr::as_str).collect();

                write!(
                    f,
                    "nixpkgs.overlays has the priority \"replace\", which would drop your changes to {} for the whole system. Give the option another priority, or customise only the package",
                    names.join(", ")
                )
            }
        }
    }
}

impl core::error::Error for CustomisedError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Argument { name: _, source } => Some(source.as_ref()),
            Self::OverlayOfSet(_) | Self::OverlaysReplaced(_) => None,
        }
    }
}

impl From<CustomisedError> for FileError {
    fn from(error: CustomisedError) -> Self {
        Self::Customised(error)
    }
}
