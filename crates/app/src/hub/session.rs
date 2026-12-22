//! One lock so a reader never sees a new target next to the old fingerprint.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use drakeflake_config::{Fleet, LayoutConfig, LayoutMode};
use drakeflake_exec::CancelToken;
use drakeflake_flake::Target;
use drakeflake_plan::ManagedState;
use drakeflake_render::UserName;

use super::error::HubError;
use super::fleet::Reload;
use super::ids::{HomeEpoch, LoadGeneration};
use super::lock;

#[derive(Debug, Clone, Default)]
pub struct SessionState {
    pub target: Option<Target>,
    /// Outlives `target` until the next load finds one, so a reload during a load is still a reload.
    pub last_target: Option<Target>,
    pub home_user: Option<UserName>,
    pub managed_setting: Option<String>,
    pub layout: LayoutConfig,
    pub written_layout: Option<LayoutConfig>,
    pub fresh: Option<String>,
    pub index_key: Option<String>,
    pub package_version: Option<String>,
    pub home_epoch: HomeEpoch,
    pub generation: LoadGeneration,
    pub auto_commit: bool,
    pub fleet: Fleet,
    /// The staged changes merged into the managed file, kept current by the changes model.
    pub staged_plan: Arc<ManagedState>,
    /// Rows on the Changes page. A deploy reads the files on disk, so it waits until they are saved.
    pub unsaved_changes: usize,
    pub load: CancelToken,
}

#[derive(Debug)]
pub struct LoadStart {
    pub generation: LoadGeneration,
    pub same_system: bool,
    pub reload: Reload,
    pub token: CancelToken,
}

#[derive(Debug, Default)]
pub struct Session {
    state: Mutex<SessionState>,
}

impl Session {
    #[cfg(test)]
    pub fn update(&self, change: impl FnOnce(&mut SessionState)) {
        change(&mut lock(&self.state));
    }

    #[cfg(test)]
    #[must_use = "the snapshot is only a copy"]
    pub fn snapshot(&self) -> SessionState {
        lock(&self.state).clone()
    }

    /// Reads several fields under one lock, so they belong to the same load.
    pub fn read<T>(&self, pick: impl FnOnce(&SessionState) -> T) -> T {
        pick(&lock(&self.state))
    }

    pub fn target(&self) -> Option<Target> {
        lock(&self.state).target.clone()
    }

    pub fn generation(&self) -> LoadGeneration {
        lock(&self.state).generation
    }

    pub fn is_current(&self, generation: LoadGeneration) -> bool {
        lock(&self.state).generation == generation
    }

    pub fn auto_commit(&self) -> bool {
        lock(&self.state).auto_commit
    }

    pub fn set_auto_commit(&self, enabled: bool) {
        lock(&self.state).auto_commit = enabled;
    }

    pub fn fleet_settings(&self) -> Fleet {
        lock(&self.state).fleet.clone()
    }

    pub fn set_fleet_settings(&self, fleet: Fleet) {
        lock(&self.state).fleet = fleet;
    }

    pub fn set_staged_plan(&self, plan: ManagedState) {
        lock(&self.state).staged_plan = Arc::new(plan);
    }

    pub fn staged_plan(&self) -> Arc<ManagedState> {
        Arc::clone(&lock(&self.state).staged_plan)
    }

    pub fn set_unsaved_changes(&self, count: usize) {
        lock(&self.state).unsaved_changes = count;
    }

    pub fn unsaved_changes(&self) -> usize {
        lock(&self.state).unsaved_changes
    }

    pub fn set_layout(&self, layout: LayoutConfig) {
        lock(&self.state).layout = layout;
    }

    pub fn layout(&self) -> LayoutConfig {
        lock(&self.state).layout.clone()
    }

    pub fn home_user(&self) -> Option<UserName> {
        lock(&self.state).home_user.clone()
    }

    pub fn select_home_user(&self, generation: LoadGeneration, user: UserName) -> bool {
        self.change_if_current(generation, |state| state.home_user = Some(user))
            .is_some()
    }

    /// The user picked this one, so no newer load may refuse it.
    pub fn choose_home_user(&self, user: UserName) -> LoadGeneration {
        let mut state = lock(&self.state);
        state.home_user = Some(user);
        state.generation
    }

    #[expect(
        clippy::significant_drop_tightening,
        reason = "the selection stays locked while posting"
    )]
    pub fn while_home_user_is(&self, user: &UserName, post: impl FnOnce()) -> bool {
        let state = lock(&self.state);

        if state.home_user.as_ref() != Some(user) {
            return false;
        }

        post();
        true
    }

    #[expect(
        clippy::significant_drop_tightening,
        reason = "the generation stays locked while posting"
    )]
    pub fn post_if_current(&self, generation: LoadGeneration, post: impl FnOnce()) -> bool {
        let state = lock(&self.state);

        if state.generation != generation {
            return false;
        }

        post();
        true
    }

    pub fn mark_fresh(&self, generation: LoadGeneration, fingerprint: Option<&str>) -> bool {
        self.change_if_current(generation, |state| {
            state.fresh = fingerprint.map(str::to_owned);
        })
        .is_some()
    }

    pub fn index_key(&self) -> Option<String> {
        lock(&self.state).index_key.clone()
    }

    pub fn set_index_key(&self, generation: LoadGeneration, key: Option<&str>) -> bool {
        self.change_if_current(generation, |state| {
            state.index_key = key.map(str::to_owned);
        })
        .is_some()
    }

    pub fn package_version(&self) -> Option<String> {
        lock(&self.state).package_version.clone()
    }

    pub fn next_home_epoch(&self, generation: LoadGeneration) -> Option<HomeEpoch> {
        self.change_if_current(generation, |state| {
            state.home_epoch = state.home_epoch.next();
            state.home_epoch
        })
    }

    pub fn home_epoch(&self) -> HomeEpoch {
        lock(&self.state).home_epoch
    }

    pub fn set_package_version(&self, generation: LoadGeneration, version: Option<&str>) -> bool {
        self.change_if_current(generation, |state| {
            state.package_version = version.map(str::to_owned);
        })
        .is_some()
    }

    pub fn set_managed_setting(&self, setting: Option<String>) {
        lock(&self.state).managed_setting = non_blank(setting);
    }

    pub fn begin_load(
        &self,
        managed_setting: Option<String>,
        is_same_system: impl Fn(Option<&Target>) -> bool,
    ) -> LoadStart {
        let mut state = lock(&self.state);

        state.generation = state.generation.next();
        let token = CancelToken::new();
        core::mem::replace(&mut state.load, token.clone()).cancel();
        let same_system = is_same_system(state.target.as_ref());

        if let Some(target) = state.target.take() {
            state.last_target = Some(target);
        }

        let reload = if is_same_system(state.last_target.as_ref()) {
            Reload::SameFlake
        } else {
            Reload::OtherFlake
        };

        state.fresh = None;
        state.index_key = None;
        state.managed_setting = non_blank(managed_setting);

        LoadStart {
            generation: state.generation,
            same_system,
            reload,
            token,
        }
    }

    pub fn cancel_load(&self) {
        lock(&self.state).load.cancel();
    }

    #[must_use = "the token is only built"]
    pub fn scoped_token(&self) -> CancelToken {
        lock(&self.state).load.child()
    }

    #[cfg(test)]
    pub fn load_token(&self) -> CancelToken {
        lock(&self.state).load.clone()
    }

    pub fn store_target_if_current(&self, generation: LoadGeneration, target: &Target) -> bool {
        self.change_if_current(generation, |state| state.target = Some(target.clone()))
            .is_some()
    }

    fn change_if_current<R>(
        &self,
        generation: LoadGeneration,
        change: impl FnOnce(&mut SessionState) -> R,
    ) -> Option<R> {
        let mut state = lock(&self.state);

        (state.generation == generation).then(|| change(&mut state))
    }

    pub fn note_written_layout(&self) -> bool {
        let mut state = lock(&self.state);

        if state.written_layout.as_ref() == Some(&state.layout) {
            return false;
        }

        state.written_layout = Some(state.layout.clone());
        true
    }

    pub fn managed_file(&self) -> Result<PathBuf, HubError> {
        let state = lock(&self.state);
        let target = state.target.as_ref().ok_or(HubError::NoTarget)?;
        let flake = target.flake.clone();
        let managed = state.managed_setting.clone();
        let mode = state.layout.mode;

        drop(state);
        resolve_managed(&flake, managed.as_deref(), mode)
    }

    pub fn generated_paths_of(&self, flake: &str) -> Vec<PathBuf> {
        let state = lock(&self.state);
        let managed = state.managed_setting.clone();
        let mode = state.layout.mode;

        drop(state);
        drakeflake_evaluate::generated_paths(flake, managed.as_deref(), mode)
    }
}

fn resolve_managed(
    flake: &str,
    managed: Option<&str>,
    mode: LayoutMode,
) -> Result<PathBuf, HubError> {
    drakeflake_file::resolve_managed_path(
        drakeflake_flake::local_flake_dir(flake).as_deref(),
        managed,
        mode,
    )
    .map_err(HubError::from)
}

fn non_blank(setting: Option<String>) -> Option<String> {
    setting.filter(|text| !text.trim().is_empty())
}

#[cfg(test)]
mod tests;
