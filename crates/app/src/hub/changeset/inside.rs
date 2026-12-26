use std::path::{Path, PathBuf};

use drakeflake_plan::has_generated_header;
use rustix::fs::{Access, access};

use super::FileError;

/// A file that may be written, with every link resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inside {
    /// Relative to the flake folder.
    pub name: String,
    pub path: PathBuf,
}

impl Inside {
    pub fn read(&self) -> Result<String, FileError> {
        std::fs::read_to_string(&self.path).map_err(|source| FileError::Missing {
            file: self.name.clone(),
            source,
        })
    }

    pub fn read_own(&self) -> Result<String, FileError> {
        let text = self.read()?;

        if has_generated_header(&text) {
            Err(FileError::Generated(self.name.clone()))
        } else {
            Ok(text)
        }
    }
}

/// `file` can be relative to the flake folder `dir`.
pub fn inside(dir: &Path, file: &Path) -> Result<Inside, FileError> {
    let shown = shown_name(dir, file);

    let resolve = |path: &Path| {
        path.canonicalize().map_err(|source| FileError::Missing {
            file: shown.clone(),
            source,
        })
    };

    let root = resolve(dir)?;
    let path = resolve(&root.join(file))?;

    let Some(name) = path.strip_prefix(&root).ok().and_then(Path::to_str) else {
        return Err(FileError::Outside(shown));
    };

    let name = name.to_owned();

    if !path.is_file() || !is_nix(&path) {
        return Err(FileError::NotAFile(shown));
    }

    // The new text replaces the file, so the folder has to be writable too.
    let writable = access(&path, Access::WRITE_OK).is_ok()
        && path
            .parent()
            .is_some_and(|folder| access(folder, Access::WRITE_OK).is_ok());

    if writable {
        Ok(Inside { name, path })
    } else {
        Err(FileError::ReadOnly(shown))
    }
}

pub fn is_nix(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "nix")
}

pub fn shown_name(dir: &Path, path: &Path) -> String {
    path.strip_prefix(dir).unwrap_or(path).display().to_string()
}
