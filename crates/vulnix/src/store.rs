use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::error::VulnixError;
use crate::report::Report;

/// A CVE the user does not want to see for a package, in any version of it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Hidden {
    pub package: String,
    pub cve: String,
}

#[derive(Debug, Clone)]
pub struct Store {
    cache: PathBuf,
    hidden: PathBuf,
}

impl Store {
    pub fn user() -> Result<Self, VulnixError> {
        let cache = drakeflake_fs::cache_dir().map_err(VulnixError::NoFolder)?;
        let state = drakeflake_fs::state_dir().map_err(VulnixError::NoFolder)?;

        Ok(Self::at(cache.join("vulnix"), &state))
    }

    pub(crate) fn at(cache: PathBuf, state: &Path) -> Self {
        Self {
            cache,
            hidden: state.join("hidden-vulnerabilities.json"),
        }
    }

    #[must_use = "only names the folder"]
    pub fn data(&self) -> PathBuf {
        self.cache.join("data")
    }

    fn report_file(&self) -> PathBuf {
        self.cache.join("report.json")
    }

    /// The last report. An unreadable one counts as none, because a scan replaces it.
    #[must_use = "only reads the report"]
    pub fn report(&self) -> Option<Report> {
        read(&self.report_file())
            .inspect_err(|error| log::warn!("no earlier vulnerability report: {error}"))
            .ok()
            .flatten()
    }

    pub fn save_report(&self, report: &Report) -> Result<(), VulnixError> {
        write(&self.report_file(), report)
    }

    pub fn hidden(&self) -> Result<BTreeSet<Hidden>, VulnixError> {
        Ok(read(&self.hidden)?.unwrap_or_default())
    }

    /// Returns what is hidden after the edit.
    pub fn edit_hidden(
        &self,
        edit: impl FnOnce(&mut BTreeSet<Hidden>),
    ) -> Result<BTreeSet<Hidden>, VulnixError> {
        let mut hidden = self.hidden()?;
        edit(&mut hidden);
        write(&self.hidden, &hidden)?;
        Ok(hidden)
    }
}

fn read<T>(path: &Path) -> Result<Option<T>, VulnixError>
where
    T: DeserializeOwned,
{
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|error| VulnixError::BadFile(path.to_owned(), error)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(VulnixError::File(path.to_owned(), error)),
    }
}

fn write(path: &Path, value: &impl Serialize) -> Result<(), VulnixError> {
    let text = serde_json::to_string(value)
        .map_err(|error| VulnixError::BadFile(path.to_owned(), error))?;

    path.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| drakeflake_fs::atomic_write(path, &text))
        .map_err(|error| VulnixError::File(path.to_owned(), error))
}

#[cfg(test)]
mod tests;
