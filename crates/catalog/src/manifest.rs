use core::fmt::Write as _;
use core::str::FromStr;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::error::CatalogError;

const FORMAT: u64 = 1;

/// What is published next to the list and the icons.
#[derive(Debug, Deserialize)]
pub struct Manifest {
    #[serde(flatten)]
    version: Version,
    files: HashMap<String, Published>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    generated: String,
    /// The commit of nixpkgs.
    revision: String,
}

#[derive(Debug, Deserialize)]
struct Published {
    size: usize,
    sha256: String,
}

#[derive(Deserialize)]
struct Format {
    format: u64,
}

impl Manifest {
    pub const fn version(&self) -> &Version {
        &self.version
    }

    pub fn check(&self, name: &'static str, path: &Path) -> Result<(), CatalogError> {
        let bytes =
            fs::read(path).map_err(|error| CatalogError::Files(path.to_path_buf(), error))?;

        let matches = self
            .files
            .get(name)
            .is_some_and(|file| file.size == bytes.len() && file.sha256 == sha256(&bytes));

        if matches {
            Ok(())
        } else {
            Err(CatalogError::Mismatch(name))
        }
    }
}

impl FromStr for Manifest {
    type Err = CatalogError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // Another format may have other fields, so its number is read alone.
        let Format { format } = serde_json::from_str(text).map_err(CatalogError::Manifest)?;

        if format != FORMAT {
            return Err(CatalogError::Format(format));
        }

        serde_json::from_str(text).map_err(CatalogError::Manifest)
    }
}

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, byte| {
            write!(hex, "{byte:02x}").ok();
            hex
        })
}

#[cfg(test)]
mod tests;
