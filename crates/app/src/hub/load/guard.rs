use drakeflake_evaluate::Cache;
use drakeflake_evaluate::cache::{PublishedCommit, Refresh, RefreshError, Wait};

use super::Loader;

/// Whether this loader already holds the cache lock through a `Refresh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheLock {
    Held,
    Free,
}

impl Loader<'_> {
    /// The lock is a file lock, so taking it again from the same process would fail.
    pub const fn holding(self, refresh: Option<&Refresh<'_>>) -> Self {
        let cache_lock = if refresh.is_some() {
            CacheLock::Held
        } else {
            CacheLock::Free
        };

        Self { cache_lock, ..self }
    }

    /// Writes outside a refresh take the lock, so a refresh never interleaves with them.
    pub fn save_to_cache(&self, cache: &Cache, write: impl FnOnce() -> bool) -> bool {
        let _lock = match self.cache_lock {
            CacheLock::Held => None,
            CacheLock::Free => match cache.lock_for_write() {
                Ok(lock) => Some(lock),
                Err(error) => {
                    log::debug!("not caching: {error}");
                    return false;
                }
            },
        };

        write()
    }

    /// Without a lock the load goes on but never marks the cache current.
    pub fn begin_refresh<'c>(&self, cache: &'c Cache) -> Result<Option<Refresh<'c>>, RefreshError> {
        let cancelled = || !self.is_current();

        match cache.begin_refresh(Wait::UnlessCancelled(&cancelled)) {
            Ok(refresh) => {
                drakeflake_evaluate::keep_names_before_update(&refresh, self.target);
                Ok(Some(refresh))
            }
            Err(RefreshError::Io(error)) => {
                log::warn!("cannot lock the cache, it stays outdated: {error}");
                Ok(None)
            }
            Err(error) => {
                log::debug!("not refreshing the cache: {error}");
                Err(error)
            }
        }
    }

    /// A superseded load leaves the fingerprint alone. GUI slots wait for the Session lock, so only the rename runs under it.
    pub fn commit(&self, refresh: Option<Refresh<'_>>, fingerprint: Option<&str>) -> bool {
        let (Some(refresh), Some(fingerprint)) = (refresh, fingerprint) else {
            log::debug!("the configuration fingerprint is not saved");
            return false;
        };

        let staged = match refresh.stage_commit(fingerprint) {
            Ok(staged) => staged,
            Err(error) => {
                log::warn!("cannot save the configuration fingerprint: {error}");
                return false;
            }
        };

        let mut published = None;
        self.post(|_| published = Some(staged.publish()));

        let Some(published) = published else {
            return false;
        };

        let saved = published
            .and_then(PublishedCommit::sync)
            .inspect_err(|error| log::warn!("cannot save the configuration fingerprint: {error}"))
            .is_ok();

        saved && self.session.mark_fresh(self.generation, Some(fingerprint))
    }
}

pub fn forget_skips(refresh: Option<&Refresh<'_>>, fingerprint: Option<&str>) -> bool {
    refresh.is_none_or(|refresh| {
        refresh
            .forget_skips_unless(fingerprint)
            .inspect_err(|error| log::warn!("cannot forget the old skip lists: {error}"))
            .is_ok()
    })
}

/// Only the selected user's values are evaluated again, the others must not pass as current.
pub fn forget_home(refresh: Option<&Refresh<'_>>) -> bool {
    refresh.is_none_or(|refresh| {
        refresh
            .forget_home()
            .inspect_err(|error| log::warn!("cannot forget the old Home Manager data: {error}"))
            .is_ok()
    })
}
