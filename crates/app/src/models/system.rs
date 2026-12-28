mod check;
mod home;
mod messages;
mod runs;
mod target;
mod tasks;
#[cfg(test)]
mod tests;

use std::rc::Rc;
use std::sync::Arc;

pub use check::check_target;
use home::HomeCheck;
use qtbridge::qobject;
use runs::RunState;
use serde_json::{Value, json};
use target::TargetState;

use crate::hub::{Answer, CacheUse, Hub, Mode, Unapplied, Warning, apply};
use crate::models::config::SavedConfig;
use crate::models::relay::Relay;

/// Bumped whenever QML starts using new slots or properties of the models.
const API_VERSION: i32 = 89;

#[derive(Default)]
pub struct SystemModel {
    hub: Arc<Hub>,
    relay: Arc<Relay>,
    config: Rc<SavedConfig>,
    target: TargetState,
    run: RunState,
    activities: Vec<String>,
    warnings: Vec<Warning>,
    unapplied: Option<Unapplied>,
    home_users: Vec<String>,
    home_user: Option<String>,
    home_check: HomeCheck,
    ui_ready: bool,
}

impl SystemModel {
    pub fn new(hub: Arc<Hub>, relay: Arc<Relay>, config: Rc<SavedConfig>) -> Self {
        let target = config.read(|saved| {
            TargetState::from(&config.overrides().apply(&saved.targets.active().nix))
        });

        Self {
            hub,
            relay,
            config,
            target,
            ..Self::default()
        }
    }
}

#[qobject]
impl SystemModel {
    qproperty!("flake", Read = flake, Notify = state_changed);
    qproperty!("host", Read = host, Notify = state_changed);
    qproperty!("kind", Read = kind, Notify = state_changed);
    qproperty!("hosts", Read = hosts, Notify = state_changed);
    qproperty!("capabilities", Read = capabilities, Notify = state_changed);
    qproperty!("managed_path", Read = managed_path, Notify = state_changed);
    qproperty!(
        "managed_setting",
        Read = managed_setting,
        Notify = state_changed
    );
    qproperty!("target_error", Read = target_error, Notify = state_changed);
    qproperty!("target_ready", Read = target_ready, Notify = state_changed);
    qproperty!("running", Read = running, Notify = state_changed);
    qproperty!("operation", Read = operation, Notify = state_changed);
    qproperty!(
        "asks_password",
        Read = asks_password,
        Notify = state_changed
    );
    qproperty!("guard_until", Read = guard_until, Notify = state_changed);
    qproperty!("last_result", Read = last_result, Notify = state_changed);
    qproperty!("last_mode", Read = last_mode, Notify = state_changed);
    qproperty!("last_stop", Read = last_stop, Notify = state_changed);
    qproperty!("apply_stop", Read = apply_stop, Notify = state_changed);
    qproperty!("last_commit", Read = last_commit, Notify = state_changed);
    qproperty!("can_restore", Read = can_restore, Notify = state_changed);
    qproperty!("lock_updated", Read = lock_updated, Notify = state_changed);
    qproperty!("activity", Read = activity, Notify = state_changed);
    qproperty!("busy", Read = busy, Notify = state_changed);
    qproperty!("warnings", Read = warnings, Notify = state_changed);
    qproperty!("unapplied", Read = unapplied, Notify = state_changed);
    qproperty!("tried_mode", Read = tried_mode, Notify = state_changed);
    qproperty!("home_users", Read = home_users, Notify = state_changed);
    qproperty!("home_user", Read = home_user, Notify = state_changed);
    qproperty!("home_state", Read = home_state, Notify = state_changed);
    qproperty!("home_error", Read = home_error, Notify = state_changed);

    pub fn flake(&self) -> String {
        self.target.flake().to_owned()
    }

    pub fn host(&self) -> String {
        self.target
            .host()
            .map_or("", drakeflake_render::HostName::as_str)
            .to_owned()
    }

    pub fn kind(&self) -> String {
        self.target
            .kind()
            .map_or("", drakeflake_flake::SystemKind::as_str)
            .to_owned()
    }

    pub fn hosts(&self) -> Value {
        self.target.hosts_json()
    }

    pub fn capabilities(&self) -> Value {
        self.target.capabilities().with_installed_programs().into()
    }

    pub fn managed_path(&self) -> String {
        self.target
            .managed_path()
            .map(|path| path.display().to_string())
            .unwrap_or_default()
    }

    pub fn managed_setting(&self) -> String {
        self.target.managed_setting().unwrap_or_default().to_owned()
    }

    pub fn target_error(&self) -> String {
        self.target.error().unwrap_or_default().to_owned()
    }

    pub const fn target_ready(&self) -> bool {
        self.target.is_ready()
    }

    pub const fn running(&self) -> bool {
        self.run.running()
    }

    pub fn operation(&self) -> String {
        self.run.operation().to_owned()
    }

    pub const fn asks_password(&self) -> bool {
        self.run.asks_password()
    }

    pub fn guard_until(&self) -> i64 {
        self.run.guard_until().unwrap_or_default()
    }

    pub fn last_result(&self) -> String {
        self.run.last_result().to_string()
    }

    pub fn last_mode(&self) -> String {
        self.run.mode().to_owned()
    }

    pub fn last_stop(&self) -> String {
        self.run.stop().to_owned()
    }

    pub fn apply_stop(&self) -> String {
        self.run.apply_stop().to_owned()
    }

    pub fn last_commit(&self) -> String {
        self.run.last_commit().unwrap_or_default().to_owned()
    }

    pub const fn can_restore(&self) -> bool {
        self.run.can_restore()
    }

    pub fn lock_updated(&self) -> bool {
        self.run.lock_updated()
    }

    pub fn activity(&self) -> String {
        self.activities.join("\n")
    }

    pub const fn busy(&self) -> bool {
        !self.activities.is_empty()
    }

    pub fn warnings(&self) -> Value {
        json!(self.warnings)
    }

    pub fn unapplied(&self) -> String {
        self.unapplied
            .map_or("", |unapplied| unapplied.attempt.as_str())
            .to_owned()
    }

    pub fn tried_mode(&self) -> String {
        self.unapplied
            .and_then(|unapplied| unapplied.tried)
            .map_or("", Mode::verb)
            .to_owned()
    }

    pub fn home_users(&self) -> Value {
        json!(self.home_users)
    }

    pub fn home_user(&self) -> String {
        self.home_user.clone().unwrap_or_default()
    }

    pub fn home_state(&self) -> String {
        self.home_check.state(&self.home_users).to_owned()
    }

    pub fn home_error(&self) -> String {
        self.home_check.error().to_owned()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        self.drain_mail();
    }

    #[qslot]
    pub const fn ui_ready(&mut self) {
        self.ui_ready = true;
    }

    #[qslot]
    pub fn start(&self) {
        self.load_configured();
    }

    #[qslot]
    pub fn answer_guard(&mut self, keep: bool) {
        self.hub.answer(if keep { Answer::Yes } else { Answer::No });
        self.run.answered();
        self.state_changed();
    }

    #[qslot]
    pub fn retarget(&mut self, flake: String, host: String, file: String, kind: String) -> String {
        let refusal = self.choose_target(flake.trim(), host.trim(), file.trim(), &kind);
        self.state_changed();
        refusal
    }

    #[qslot]
    pub fn reload(&mut self) {
        self.reload_target(CacheUse::Reuse);
        self.state_changed();
    }

    #[qslot]
    pub fn rebuild_caches(&mut self) {
        self.reload_target(CacheUse::Rebuild);
        self.state_changed();
    }

    #[qslot]
    #[expect(clippy::unused_self, reason = "qtbridge slots are methods")]
    pub const fn api_version(&self) -> i32 {
        API_VERSION
    }

    #[qslot]
    #[expect(clippy::unused_self, reason = "qtbridge slots are methods")]
    pub fn selftest(&self, name: String) -> String {
        std::env::var(format!("DRAKEFLAKE_SELFTEST_{}", name.to_uppercase())).unwrap_or_default()
    }

    #[qslot]
    #[expect(clippy::unused_self, reason = "qtbridge slots are methods")]
    pub fn set_window_dirty(&self, dirty: bool) {
        crate::macos::window::set_window_dirty(dirty);
    }

    #[qslot]
    pub fn cancel(&self) {
        log::info!("cancel requested");
        self.hub.cancel_apply();
    }

    #[qslot]
    pub fn select_home_user(&mut self, user: String) {
        self.choose_home_user(user);
    }

    #[qslot]
    pub fn track_in_git(&self) {
        log::info!("adding the generated files to git");
        apply::track_in_git(&self.hub);
    }

    #[qslot]
    pub fn apply(&mut self, mode: String) {
        self.start_apply(&mode);
    }

    #[qslot]
    pub fn review_apply(&mut self, mode: String) {
        self.start_review(&mode);
    }

    #[qslot]
    pub fn rebuild(&mut self, mode: String) -> String {
        self.start_rebuild(&mode)
    }

    #[qslot]
    pub fn update_lock(&mut self, names: Value) -> String {
        self.start_lock_update(&names)
    }

    #[qslot]
    pub fn restore_backup(&mut self) {
        self.start_restore_backup();
    }

    #[qslot]
    pub fn restore_history(&mut self, file: String) {
        self.start_restore_history(file);
    }

    #[qslot]
    pub fn generation_action(&mut self, id: i32, action: String) {
        self.start_generation_action(id, &action);
    }

    #[qslot]
    pub fn clean_up(&mut self, keep: i32, days: i32, keep_shells: bool, optimise: bool) {
        self.start_cleanup(keep, days, keep_shells, optimise);
    }

    #[qslot]
    pub fn build_image(&mut self, host: String, format: String) {
        self.start_image_build(&host, format);
    }

    #[qslot]
    pub fn start_vm(&mut self, host: String) {
        self.start_vm_of(&host);
    }
}
