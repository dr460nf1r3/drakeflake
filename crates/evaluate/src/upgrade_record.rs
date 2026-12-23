//! The last check with the newest inputs, which the Upgrade Assistant and the tray share.

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use drakeflake_flake::{Notice, Problem};
use drakeflake_fs::DirsError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpgradeRecord {
    /// Seconds since the epoch.
    pub checked_at: i64,
    /// The option of each notice, or its first line.
    pub notices: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct UpgradeRecordFile(PathBuf);

impl UpgradeRecord {
    #[must_use = "only builds the record"]
    pub fn new<'a>(notices: impl IntoIterator<Item = &'a Notice>, checked_at: i64) -> Self {
        Self {
            checked_at,
            notices: notices.into_iter().map(label).collect(),
        }
    }
}

impl UpgradeRecordFile {
    pub fn of(flake: &Path, host: &str) -> Result<Self, DirsError> {
        Ok(Self::at(&drakeflake_fs::cache_dir()?, flake, host))
    }

    fn at(cache: &Path, flake: &Path, host: &str) -> Self {
        let key = drakeflake_fs::fnv1a_hex(format!("{}#{host}", flake.display()).as_bytes());

        Self(cache.join("upgrade").join(format!("{key}.json")))
    }

    /// An unreadable record counts as none, because the next check replaces it.
    #[must_use = "only reads the record"]
    pub fn read(&self) -> Option<UpgradeRecord> {
        let text = match std::fs::read_to_string(&self.0) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return None,
            Err(error) => {
                log::warn!("cannot read {}: {error}", self.0.display());
                return None;
            }
        };

        serde_json::from_str(&text)
            .inspect_err(|error| log::warn!("cannot read {}: {error}", self.0.display()))
            .ok()
    }

    pub fn save(&self, record: &UpgradeRecord) -> io::Result<()> {
        if let Some(dir) = self.0.parent() {
            std::fs::create_dir_all(dir)?;
        }

        drakeflake_fs::atomic_write(&self.0, &serde_json::to_string(record)?)
    }
}

fn label(notice: &Notice) -> String {
    match &notice.problem {
        Problem::Option {
            name,
            files: _,
            fix: _,
        } => name.to_string(),
        Problem::Other => notice.text.lines().next().unwrap_or_default().to_owned(),
    }
}

#[cfg(test)]
mod tests;
