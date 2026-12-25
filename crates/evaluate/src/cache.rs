mod answers;
mod merge;
mod refresh;
mod search;

use std::path::{Path, PathBuf};
use std::{fs, io};

pub use answers::Stored;
use drakeflake_flake::{OptionSource, Target};
use drakeflake_fs::fnv1a_hex;
pub use refresh::{PublishedCommit, Refresh, RefreshError, StagedCommit, Wait, WriteLock};

pub(crate) const FINGERPRINT_FILE: &str = "fingerprint";
pub(crate) const HOME_FILE_PREFIX: &str = "hm-";
pub(crate) const HOME_USERS_FILE: &str = "home-users.json";
pub(crate) const INSTALLED_FILE: &str = "installed.json";
pub(crate) const OPTIONS_FILE: &str = "options.json";
/// Names the `flake.lock` the cached options belong to.
pub(crate) const OPTIONS_LOCK_FILE: &str = "options-lock";
pub(crate) const OPTIONS_SKIP_FILE: &str = "options-skip.json";
pub(crate) const PACKAGES_FILE: &str = "packages.json";
pub(crate) const PACKAGES_SKIP_FILE: &str = "packages-skip.json";
pub(crate) const SKIP_SUFFIX: &str = "-skip.json";
pub(crate) const VALUES_FILE: &str = "values.json";
pub(crate) const VALUES_SKIP_FILE: &str = "values-skip.json";

/// Whether an answer stored for the same flake may stand in for an evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheUse {
    Reuse,
    Rebuild,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cache {
    dir: Option<PathBuf>,
}

impl Cache {
    #[must_use = "the cache is only located, nothing is read or written"]
    pub const fn at(dir: PathBuf) -> Self {
        Self { dir: Some(dir) }
    }

    #[must_use = "the cache is only located, nothing is read or written"]
    pub fn for_target(target: &Target) -> Self {
        Self::for_target_in(user_root().as_deref(), target)
    }

    /// `root` is `None` when there is no cache folder, and then nothing is cached.
    #[must_use = "the cache is only located, nothing is read or written"]
    pub fn for_target_in(root: Option<&Path>, target: &Target) -> Self {
        Self::keyed(
            root,
            &format!(
                "{}#{}#{}",
                target.flake.trim(),
                target.kind.as_str(),
                target.host
            ),
        )
    }

    #[must_use = "the cache is only located, nothing is read or written"]
    pub fn for_flake(flake: &str) -> Self {
        Self::for_flake_in(user_root().as_deref(), flake)
    }

    #[must_use = "the cache is only located, nothing is read or written"]
    pub fn for_flake_in(root: Option<&Path>, flake: &str) -> Self {
        Self::keyed(root, &format!("{}#", flake.trim()))
    }

    fn keyed(root: Option<&Path>, key: &str) -> Self {
        let dir = root.map(|root| root.join(fnv1a_hex(key.as_bytes())));

        Self { dir }
    }

    /// Without reading the file, which may be many megabytes.
    #[must_use = "only checks for the file"]
    pub(crate) fn contains(&self, name: &str) -> bool {
        self.dir
            .as_ref()
            .is_some_and(|dir| dir.join(name).is_file())
    }

    #[must_use = "the cached text is the only result of reading it"]
    pub(crate) fn read(&self, name: &str) -> Option<String> {
        let path = self.dir.as_ref()?.join(name);

        match fs::read_to_string(&path) {
            Ok(text) => Some(text),
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                log::debug!("cache miss: {}", path.display());
                None
            }
            Err(err) => {
                log::warn!("cannot read cache file {}: {err}", path.display());
                None
            }
        }
    }

    #[must_use = "the parsed file is the only result of reading it"]
    pub(crate) fn read_parsed<T, E>(
        &self,
        name: &str,
        parse: impl FnOnce(&str) -> Result<T, E>,
    ) -> Option<T>
    where
        E: core::fmt::Display,
    {
        parse(&self.read(name)?)
            .inspect_err(|err| log::warn!("ignoring corrupt cache file {name}: {err:#}"))
            .ok()
    }

    /// A failed write is logged here, and the caller must not count the file as saved.
    pub(crate) fn write(&self, name: &str, text: &str) -> io::Result<()> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };

        let path = dir.join(name);

        fs::create_dir_all(dir)
            .and_then(|()| drakeflake_fs::atomic_write(&path, text))
            .inspect_err(|err| log::warn!("cannot write cache file {}: {err}", path.display()))
    }

    #[must_use = "the cached list is the only result of reading it"]
    pub(crate) fn read_list(&self, name: &str) -> Vec<String> {
        self.read_parsed(name, |text| serde_json::from_str::<Vec<String>>(text))
            .unwrap_or_default()
    }

    pub(crate) fn write_list(&self, name: &str, items: &[impl serde::Serialize]) -> io::Result<()> {
        let text = serde_json::to_string(items)
            .inspect_err(|err| log::warn!("cannot serialise cache file {name}: {err}"))?;

        self.write(name, &text)
    }

    /// The files whose names start with `prefix`, the newest first.
    pub(crate) fn newest(&self, prefix: &str) -> Vec<String> {
        let mut files: Vec<_> = self
            .dir
            .iter()
            .flat_map(fs::read_dir)
            .flatten()
            .flatten()
            .filter_map(|file| {
                let name = file.file_name().into_string().ok()?;
                let written = file.metadata().ok()?.modified().ok()?;
                name.starts_with(prefix).then_some((written, name))
            })
            .collect();

        files.sort_unstable_by(|first, second| second.cmp(first));
        files.into_iter().map(|(_, name)| name).collect()
    }

    #[must_use = "the answer decides whether the cache is used"]
    pub fn is_current(&self, fingerprint: Option<&str>) -> bool {
        fingerprint.is_some() && self.current_fingerprint().as_deref() == fingerprint
    }

    /// The fingerprint, provided every data file it vouches for exists.
    fn current_fingerprint(&self) -> Option<String> {
        let dir = self.dir.as_ref()?;

        let complete = [OPTIONS_FILE, VALUES_FILE, PACKAGES_FILE, INSTALLED_FILE]
            .iter()
            .all(|name| self.contains(name));

        let fingerprint = complete.then(|| self.read(FINGERPRINT_FILE)).flatten();

        log::debug!(
            "cache {}: complete {complete}, fingerprint {fingerprint:?}",
            dir.display()
        );
        fingerprint
    }

    /// `false` when there was no cache.
    pub fn delete(&self) -> io::Result<bool> {
        match self.dir.as_ref().map(fs::remove_dir_all) {
            None => Ok(false),
            Some(Err(error)) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Some(result) => result.map(|()| true),
        }
    }

    pub(crate) fn remove(&self, name: &str) -> io::Result<()> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };

        let path = dir.join(name);

        remove_if_present(&path)
            .inspect_err(|err| log::warn!("cannot remove {}: {err}", path.display()))
    }
}

/// Where a skip list waits after the flake changed, until its names were tried again.
pub(crate) fn old_skip_file(name: &str) -> String {
    let stem = name.strip_suffix(SKIP_SUFFIX).unwrap_or(name);

    format!("{stem}-skip-old.json")
}

/// Holds the names of the options in `name` as they were before the last update of the inputs.
pub(crate) fn before_file(name: &str) -> String {
    format!("{}-before.json", name.strip_suffix(".json").unwrap_or(name))
}

/// The file `name` of an option tree. A user name is hashed, so it never leaves the folder.
pub(crate) fn tree_file(tree: &OptionSource, name: &str) -> String {
    match tree {
        OptionSource::System | OptionSource::Home => name.to_owned(),
        OptionSource::HomeManager(user) => format!(
            "{HOME_FILE_PREFIX}{}-{name}",
            fnv1a_hex(user.as_str().as_bytes())
        ),
    }
}

/// The user's cache folder, `None` when there is none to write to.
#[must_use = "the folder is only looked up"]
pub fn user_root() -> Option<PathBuf> {
    drakeflake_fs::cache_dir()
        .inspect_err(|err| log::warn!("not caching: {err}"))
        .ok()
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests;
