use std::fs;
use std::path::{Path, PathBuf};

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_flake::git_root;

use super::super::changeset::ENVRC;
use super::HubError;

/// Longer ones are not shown whole.
const ENVRC_BYTES: usize = 4000;

/// What a project folder already holds. Nothing in it is evaluated for this.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub contents: Contents,
    pub repository: bool,
    /// The start of the text.
    pub envrc: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contents {
    Missing,
    Empty,
    Files,
    Flake,
}

impl Contents {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Empty => "empty",
            Self::Files => "files",
            Self::Flake => "flake",
        }
    }
}

impl Folder {
    pub fn at(dir: &Path) -> Self {
        Self {
            contents: contents(dir),
            repository: git_root(dir).is_some(),
            envrc: envrc(dir),
        }
    }
}

/// The folder that the user picked, with every link resolved.
pub fn chosen_folder(picked: &str) -> Result<PathBuf, HubError> {
    let refused = |reason: &str| HubError::invalid(format!("{picked}: {reason}"));

    let dir = Path::new(picked)
        .canonicalize()
        .map_err(|error| refused(&error.to_string()))?;

    if !dir.is_dir() {
        return Err(refused("This is not a folder."));
    }

    // The list is saved as text, and the path is typed into a terminal.
    if dir
        .to_str()
        .is_none_or(|path| path.contains(char::is_control))
    {
        return Err(refused(
            "The name of the folder has characters that cannot be used here.",
        ));
    }

    Ok(dir)
}

fn contents(dir: &Path) -> Contents {
    let Ok(mut entries) = fs::read_dir(dir) else {
        return Contents::Missing;
    };

    if dir.join(FLAKE_FILE).symlink_metadata().is_ok() {
        Contents::Flake
    } else if entries.next().is_none() {
        Contents::Empty
    } else {
        Contents::Files
    }
}

fn envrc(dir: &Path) -> Option<String> {
    let path = dir.join(ENVRC);
    path.symlink_metadata().ok()?;

    let mut text = fs::metadata(&path)
        .ok()
        .filter(fs::Metadata::is_file)
        .and_then(|_| fs::read(&path).ok())
        .unwrap_or_default();

    text.truncate(ENVRC_BYTES);
    Some(String::from_utf8_lossy(&text).into_owned())
}
