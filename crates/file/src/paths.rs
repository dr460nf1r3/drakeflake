use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use drakeflake_config::LayoutMode;
use drakeflake_plan::{FILE_NAME, has_generated_header};

use crate::error::FileError;
use crate::file_list::listed_parts;
use crate::rendered::generated_parts;

/// Split layouts get a folder entry of their own, so the folder can be imported.
pub const FOLDER_ENTRY: &str = "default.nix";
pub const DEFAULT_FOLDER: &str = "drakeflake";

/// The generated entry of the other kind of layout and its parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Superseded {
    pub entry: PathBuf,
    pub parts: Vec<PathBuf>,
}

/// The parts folder relative to the entry's folder, `None` when the parts sit beside a folder entry.
#[must_use = "the folder is only computed"]
pub fn settings_folder(entry: &Path) -> Option<String> {
    if entry.file_name().is_some_and(|name| name == FOLDER_ENTRY) {
        return None;
    }

    Some(entry.file_stem().map_or_else(
        || DEFAULT_FOLDER.to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    ))
}

/// Where the other kind of layout keeps its entry in the same output folder.
/// `None` when that path is one of `saved`, the entries of the saved targets.
#[must_use = "only names the path, the file may not exist"]
pub fn superseded_entry(entry: &Path, saved: &[PathBuf]) -> Option<PathBuf> {
    let name = entry.file_name()?;

    let other = if name == FILE_NAME {
        FOLDER_ENTRY
    } else if name == FOLDER_ENTRY {
        FILE_NAME
    } else {
        return None;
    };

    let path = entry.with_file_name(other);
    (!is_among(&path, saved)).then_some(path)
}

#[must_use = "only compares the paths"]
pub fn is_among(path: &Path, saved: &[PathBuf]) -> bool {
    let path = resolve_existing(path);
    saved.iter().any(|other| resolve_existing(other) == path)
}

/// `None` for a missing or hand-written file.
pub fn read_generated(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(has_generated_header(&text).then_some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Importing both entries would define everything twice, so the other one is replaced.
pub fn superseded(entry: &Path, saved: &[PathBuf]) -> Result<Option<Superseded>, FileError> {
    let Some(other) = superseded_entry(entry, saved) else {
        return Ok(None);
    };

    let text = match read_generated(&other) {
        Ok(Some(text)) => text,
        Ok(None) => return Ok(None),
        Err(source) => {
            return Err(FileError::Read {
                path: other,
                source,
            });
        }
    };

    // Parts beside a folder entry without a file list cannot be told apart from other files, so they stay.
    let parts = match (listed_parts(&other, &text), settings_folder(&other)) {
        (Some(parts), _) => parts,
        (None, Some(folder)) => {
            generated_parts(&other.with_file_name(folder)).map_err(FileError::Refused)?
        }
        (None, None) => Vec::new(),
    };

    Ok(Some(Superseded {
        entry: other,
        parts,
    }))
}

#[must_use = "the path is only computed, nothing is created"]
pub fn managed_path(flake_dir: &Path) -> PathBuf {
    flake_dir.join(FILE_NAME)
}

/// Turns `~/` into the home folder.
#[must_use = "the path is only computed"]
pub fn expand_home(text: &str) -> PathBuf {
    text.strip_prefix("~/")
        .and_then(|rest| drakeflake_fs::home_dir().map(|home| home.join(rest)))
        .unwrap_or_else(|| PathBuf::from(text))
}

pub fn resolve_managed_path(
    flake_dir: Option<&Path>,
    configured: Option<&str>,
    mode: LayoutMode,
) -> Result<PathBuf, FileError> {
    let Some(text) = configured.map(str::trim).filter(|text| !text.is_empty()) else {
        return flake_dir.map(managed_path).ok_or(FileError::NoLocalFlake);
    };

    let path = expand_home(text.strip_prefix("file://").unwrap_or(text));

    if !path.is_absolute() {
        return Err(FileError::OutputNotAbsolute(text.to_owned()));
    }

    if text.ends_with('/') {
        return Ok(path.join(entry_name(mode)));
    }

    // A symlinked folder is read as the link, so the resolved path stays the configured one.
    if fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_dir()) {
        return Ok(path.join(entry_name(mode)));
    }

    if path.extension().is_some_and(|ext| ext == "nix") {
        Ok(path)
    } else {
        Err(FileError::OutputNotNix(text.to_owned()))
    }
}

const fn entry_name(mode: LayoutMode) -> &'static str {
    match mode {
        LayoutMode::Single => FILE_NAME,
        LayoutMode::Area | LayoutMode::AreaModule => FOLDER_ENTRY,
    }
}

/// Flakes can only import files inside themselves.
#[must_use = "only compares the paths"]
pub fn is_inside(dir: &Path, file: &Path) -> bool {
    let Some(parent) = file.parent() else {
        return false;
    };

    resolve_existing(parent).starts_with(resolve_existing(dir))
}

/// Resolves the nearest existing ancestor, since a managed folder is created on save.
#[must_use = "only resolves the path"]
pub fn resolve_existing(path: &Path) -> PathBuf {
    path.ancestors()
        .find_map(|ancestor| {
            let real = ancestor.canonicalize().ok()?;
            let rest = path.strip_prefix(ancestor).ok()?;
            Some(real.join(rest))
        })
        .unwrap_or_else(|| path.to_path_buf())
}

pub fn file_name_of(path: &Path) -> String {
    raw_file_name_of(path).to_string_lossy().into_owned()
}

pub fn raw_file_name_of(path: &Path) -> &OsStr {
    path.file_name().unwrap_or_else(|| OsStr::new(FILE_NAME))
}
