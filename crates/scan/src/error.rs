use core::fmt;
use std::io;
use std::path::PathBuf;

use crate::mounts::MOUNT_TABLE;

#[derive(Debug)]
pub enum ScanError {
    Open { path: PathBuf, source: io::Error },
    MountTable(io::Error),
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::MountTable(source) => write!(f, "cannot read {MOUNT_TABLE}: {source}"),
        }
    }
}

impl core::error::Error for ScanError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Open { path: _, source } | Self::MountTable(source) => Some(source),
        }
    }
}
