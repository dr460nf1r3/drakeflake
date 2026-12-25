use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::error::VulnixError;
use crate::report::Report;

/// A CVE of a package, in any version of it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PackageCve {
    pub package: String,
    pub cve: String,
}

#[derive(Debug, Clone)]
pub struct Store {
    cache: PathBuf,
    report: PathBuf,
    hidden: PathBuf,
    seen: PathBuf,
}

impl Store {
    pub fn user() -> Result<Self, VulnixError> {
        let cache = drakeflake_fs::cache_dir().map_err(VulnixError::NoFolder)?;
        let state = drakeflake_fs::state_dir().map_err(VulnixError::NoFolder)?;

        Ok(Self::at(cache.join("vulnix"), &state))
    }

    /// Apart from the reports of the system, which the tray compares with its own scans.
    pub fn home() -> Result<Self, VulnixError> {
        Self::user().map(Self::for_home)
    }

    fn for_home(self) -> Self {
        Self {
            report: self.cache.join("home-report.json"),
            seen: self.seen.with_file_name("seen-home-vulnerabilities.json"),
            ..self
        }
    }

    #[must_use = "only names the files"]
    pub fn at(cache: PathBuf, state: &Path) -> Self {
        Self {
            report: cache.join("report.json"),
            cache,
            hidden: state.join("hidden-vulnerabilities.json"),
            seen: state.join("seen-vulnerabilities.json"),
        }
    }

    #[must_use = "only names the folder"]
    pub fn data(&self) -> PathBuf {
        self.cache.join("data")
    }

    /// The last report. An unreadable one counts as none, because a scan replaces it.
    #[must_use = "only reads the report"]
    pub fn report(&self) -> Option<Report> {
        read(&self.report)
            .inspect_err(|error| log::warn!("no earlier vulnerability report: {error}"))
            .ok()
            .flatten()
    }

    pub fn save_report(&self, report: &Report) -> Result<(), VulnixError> {
        write(&self.report, report)
    }

    pub fn hidden(&self) -> Result<BTreeSet<PackageCve>, VulnixError> {
        Ok(read(&self.hidden)?.unwrap_or_default())
    }

    pub fn mark_seen(&self, report: &Report) -> Result<(), VulnixError> {
        write(&self.seen, &report.entries())
    }

    /// The entries the user has neither seen nor hidden. None before the first look at a report.
    pub fn unseen(&self, report: &Report) -> Result<BTreeSet<PackageCve>, VulnixError> {
        let Some(seen) = read::<BTreeSet<PackageCve>>(&self.seen)? else {
            return Ok(BTreeSet::new());
        };

        let hidden = self.hidden()?;
        let mut entries = report.entries();
        entries.retain(|entry| !seen.contains(entry) && !hidden.contains(entry));

        Ok(entries)
    }

    /// Returns what is hidden after the edit.
    pub fn edit_hidden(
        &self,
        edit: impl FnOnce(&mut BTreeSet<PackageCve>),
    ) -> Result<BTreeSet<PackageCve>, VulnixError> {
        let _lock = drakeflake_fs::lock_beside(&self.hidden)
            .map_err(|error| VulnixError::File(self.hidden.clone(), error))?;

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
