use std::path::{Path, PathBuf};

use drakeflake_evaluate::Cache;
use drakeflake_flake::{SystemKind, Target};
use drakeflake_render::HostName;

/// Where the caches of every target live, so tests can point the hub away from the user's cache.
#[derive(Debug)]
pub struct CacheRoot {
    root: Option<PathBuf>,
    #[cfg(test)]
    _temporary: Option<tempfile::TempDir>,
}

impl CacheRoot {
    #[cfg_attr(
        test,
        expect(dead_code, reason = "test hubs cache in a temporary folder")
    )]
    #[must_use = "the folder is only looked up"]
    pub fn user() -> Self {
        Self {
            root: drakeflake_evaluate::cache::user_root(),
            #[cfg(test)]
            _temporary: None,
        }
    }

    /// Removed with the hub, also when a test fails.
    #[cfg(test)]
    pub fn temporary() -> Self {
        let temporary = tempfile::tempdir().unwrap_or_else(|error| panic!("no temp dir: {error}"));

        Self {
            root: Some(temporary.path().to_path_buf()),
            _temporary: Some(temporary),
        }
    }

    #[must_use = "the folder is only looked up"]
    pub fn path(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    #[must_use = "the cache is only located, nothing is read or written"]
    pub fn for_target(&self, target: &Target) -> Cache {
        Cache::for_target_in(self.path(), target)
    }

    /// The folder is named after a hash of the target, never after text of the user.
    pub fn forget(&self, flake: &str, host: &HostName) {
        for kind in [SystemKind::NixOs, SystemKind::Darwin, SystemKind::Home] {
            let cache = self.for_target(&Target {
                flake: flake.to_owned(),
                host: host.clone(),
                kind,
            });

            match cache.dir().map(std::fs::remove_dir_all) {
                Some(Err(error)) if error.kind() != std::io::ErrorKind::NotFound => {
                    log::warn!("the cache of {flake}#{host} stays: {error}");
                }
                Some(Ok(())) => log::info!("removed the cache of {flake}#{host}"),
                Some(Err(_)) | None => {}
            }
        }
    }

    #[must_use = "the cache is only located, nothing is read or written"]
    pub fn for_flake(&self, flake: &str) -> Cache {
        Cache::for_flake_in(self.path(), flake)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheUse {
    Reuse,
    Rebuild,
}
