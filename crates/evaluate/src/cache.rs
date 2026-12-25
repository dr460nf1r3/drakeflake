mod refresh;

use std::path::{Path, PathBuf};
use std::{fs, io};

use drakeflake_flake::Target;
use drakeflake_fs::fnv1a_hex;
pub use refresh::{PublishedCommit, Refresh, RefreshError, StagedCommit, Wait, WriteLock};

pub(crate) const APP_PACKAGES_FILE: &str = "app-packages.json";
pub const FINGERPRINT_FILE: &str = "fingerprint";
pub const FLEET_FILE: &str = "fleet.json";
pub const HOME_FILE_PREFIX: &str = "hm-";
pub const HOME_VALUES_SUFFIX: &str = "-values.json";
pub const HOME_USERS_FILE: &str = "home-users.json";
pub const HOSTS_FILE: &str = "hosts.json";
pub const INSTALLED_FILE: &str = "installed.json";
pub const OPTIONS_FILE: &str = "options.json";
/// Names the `flake.lock` the cached options belong to.
pub(crate) const OPTIONS_LOCK_FILE: &str = "options-lock";
pub(crate) const BEFORE_SUFFIX: &str = "-before.json";
pub const HOME_OPTIONS_SUFFIX: &str = "-options.json";
pub const OPTIONS_KEY_FILE: &str = "options-key";
pub(crate) const OPTIONS_SKIP_FILE: &str = "options-skip.json";
pub(crate) const OLD_SKIP_SUFFIX: &str = "-skip-old.json";
pub const SKIP_SUFFIX: &str = "-skip.json";
pub const PACKAGES_FILE: &str = "packages.json";
pub const PACKAGE_USERS_FILE: &str = "package-users.json";
pub const PACKAGES_SKIP_FILE: &str = "packages-skip.json";
pub(crate) const PERSISTENCE_FILE: &str = "persistence.json";
pub(crate) const SECRETS_FILE: &str = "secrets.json";
pub(crate) const SYSTEMS_FILE: &str = "fleet-systems.json";
pub(crate) const VERDICTS_FILE: &str = "fleet-verdicts.json";
pub const VALUES_FILE: &str = "values.json";
pub const VALUES_SKIP_FILE: &str = "values-skip.json";

#[derive(Debug)]
pub struct Cache {
    dir: Option<PathBuf>,
}

impl Cache {
    #[must_use = "the cache is only located, nothing is read or written"]
    pub const fn at(dir: PathBuf) -> Self {
        Self { dir: Some(dir) }
    }

    #[must_use = "the folder is only named, nothing is read"]
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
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
    pub fn contains(&self, name: &str) -> bool {
        self.dir
            .as_ref()
            .is_some_and(|dir| dir.join(name).is_file())
    }

    #[must_use = "the cached text is the only result of reading it"]
    pub fn read(&self, name: &str) -> Option<String> {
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
    pub fn read_parsed<T, E>(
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
    pub fn write(&self, name: &str, text: &str) -> io::Result<()> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };

        let path = dir.join(name);

        fs::create_dir_all(dir)
            .and_then(|()| drakeflake_fs::atomic_write(&path, text))
            .inspect_err(|err| log::warn!("cannot write cache file {}: {err}", path.display()))
    }

    #[must_use = "the cached list is the only result of reading it"]
    pub fn read_list(&self, name: &str) -> Vec<String> {
        self.read_parsed(name, |text| serde_json::from_str::<Vec<String>>(text))
            .unwrap_or_default()
    }

    pub fn write_list(&self, name: &str, items: &[impl serde::Serialize]) -> io::Result<()> {
        let text = serde_json::to_string(items)
            .inspect_err(|err| log::warn!("cannot serialise cache file {name}: {err}"))?;

        self.write(name, &text)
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

    pub fn remove(&self, name: &str) -> io::Result<()> {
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

    format!("{stem}{OLD_SKIP_SUFFIX}")
}

/// Holds the names of the options in `name` as they were before the last update of the inputs.
#[must_use = "the file is only named"]
pub fn before_file(name: &str) -> String {
    format!(
        "{}{BEFORE_SUFFIX}",
        name.strip_suffix(".json").unwrap_or(name)
    )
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
