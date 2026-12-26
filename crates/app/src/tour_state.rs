#[cfg(test)]
mod tests;

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    New,
    Running,
    Skipped,
    Done,
}

/// How far the tour got. The steps belong to QML, which starts over at one it does not know.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub status: Status,
    pub step: String,
    pub target: String,
    pub option: String,
    pub specialisation: String,
    /// The tour saw the option being staged, so it may offer to unstage it.
    pub staged: bool,
}

#[derive(Serialize, Deserialize)]
struct TourFile {
    version: u32,
    #[serde(flatten)]
    progress: Progress,
}

pub fn path() -> Result<PathBuf, drakeflake_fs::DirsError> {
    Ok(drakeflake_fs::state_dir()?.join("tour.json"))
}

#[must_use = "the loaded progress is lost"]
pub fn load_from(path: &Path) -> Progress {
    let text = match std::fs::read(path) {
        Ok(text) => text,
        Err(err) => {
            if err.kind() != io::ErrorKind::NotFound {
                log::warn!("cannot read {}: {err}", path.display());
            }

            return Progress::default();
        }
    };

    match serde_json::from_slice::<TourFile>(&text) {
        Ok(file) if file.version == VERSION => file.progress,
        Ok(file) => {
            log::warn!(
                "{} has the unknown version {}",
                path.display(),
                file.version
            );
            Progress::default()
        }
        Err(err) => {
            log::warn!("{} is ignored: {err}", path.display());
            Progress::default()
        }
    }
}

pub fn save_to(progress: &Progress, path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let file = TourFile {
        version: VERSION,
        progress: progress.clone(),
    };

    let text = serde_json::to_string_pretty(&file).map_err(io::Error::other)?;
    drakeflake_fs::atomic_write(path, &text)
}
