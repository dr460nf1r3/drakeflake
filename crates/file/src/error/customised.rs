use drakeflake_render::PackageAttr;
use drakeflake_state::ArgumentName;
use thiserror::Error;

use super::FileError;

#[derive(Debug, Error)]
pub enum CustomisedError {
    #[error("argument {name}: {source}")]
    Argument {
        name: ArgumentName,
        source: Box<FileError>,
    },
    #[error("{0} is part of a package set, so it can only be customised as one package")]
    OverlayOfSet(PackageAttr),
    /// An option that DrakeFlake manages replaces the overlay of these packages.
    #[error(
        "nixpkgs.overlays has the priority \"replace\", which would drop your changes to {} for the whole system. Give the option another priority, or customise only the package",
        .0.iter().map(PackageAttr::as_str).collect::<Vec<_>>().join(", ")
    )]
    OverlaysReplaced(Vec<PackageAttr>),
}
