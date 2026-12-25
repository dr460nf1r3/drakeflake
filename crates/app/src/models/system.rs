mod check;
mod home;
mod messages;
mod runs;
mod target;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

pub use check::check_target;
use drakeflake_closure::Retention;
use home::HomeCheck;
use qtbridge::qobject;
use runs::RunState;
use serde_json::{Value, json};
use target::TargetState;

use crate::hub::cleanup::{CleanupRequest, Optimise};
use crate::hub::{self, Answer, CacheUse, Hub, Warning, apply, cleanup, images, review, vm};
use crate::models::config::SavedConfig;
use crate::models::generations::dev_shells;
use crate::models::relay::Relay;

/// Bumped whenever QML starts using new slots or properties of the models.
const API_VERSION: i32 = 72;

#[derive(Default)]
pub struct SystemModel {
    hub: Arc<Hub>,
    relay: Arc<Relay>,
    config: Rc<SavedConfig>,
    target: TargetState,
    run: RunState,
    activities: Vec<String>,
    warnings: Vec<Warning>,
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
    qproperty!("guard_until", Read = guard_until, Notify = state_changed);
    qproperty!("last_result", Read = last_result, Notify = state_changed);
    qproperty!("last_commit", Read = last_commit, Notify = state_changed);
    qproperty!("can_restore", Read = can_restore, Notify = state_changed);
    qproperty!("lock_updated", Read = lock_updated, Notify = state_changed);
    qproperty!("activity", Read = activity, Notify = state_changed);
    qproperty!("busy", Read = busy, Notify = state_changed);
    qproperty!("warnings", Read = warnings, Notify = state_changed);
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
        self.target.capabilities().into()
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

    pub fn guard_until(&self) -> i64 {
        self.run.guard_until().unwrap_or_default()
    }

    pub fn last_result(&self) -> String {
        self.run.last_result().to_string()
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
        let notes = self.relay.system.take();
        let messages = self.hub.mail().system.take();

        if notes.is_empty() && messages.is_empty() {
            return;
        }

        log::trace!(
            "system mailbox: {} messages, {} notes",
            messages.len(),
            notes.len()
        );

        // Notes first: they were posted by slots that ran before the hub's answers.
        for note in notes {
            self.handle_note(note);
        }

        for message in messages {
            self.handle(message);
        }

        self.state_changed();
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
        if !self.home_users.contains(&user) {
            log::warn!("ignoring unknown home manager user {user:?}");
            return;
        }

        if self.home_user.as_ref() != Some(&user) {
            log::info!("home manager user selected: {user}");
            self.home_user = Some(user.clone());
            hub::home::select_user(&self.hub, user.into());
            self.state_changed();
        }
    }

    #[qslot]
    pub fn track_in_git(&self) {
        log::info!("adding the generated files to git");
        apply::track_in_git(&self.hub);
    }

    #[qslot]
    pub fn apply(&mut self, mode: String) {
        if let Some((plan, mode)) = self.parse_apply(&mode, |can| can.apply) {
            let result = apply::start(&self.hub, plan, mode);
            self.run_started(result);
        }

        self.state_changed();
    }

    #[qslot]
    pub fn review_apply(&mut self, mode: String) {
        if let Some((plan, mode)) = self.parse_apply(&mode, |can| can.review) {
            let result = review::start(&self.hub, plan, mode);
            self.run_started(result);
            self.state_changed();
        }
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
        log::info!("restoring {file}");
        let result = apply::restore(&self.hub, PathBuf::from(file));
        self.run_started(result);
        self.state_changed();
    }

    #[qslot]
    pub fn generation_action(&mut self, id: i32, action: String) {
        self.start_generation_action(id, &action);
    }

    #[qslot]
    pub fn clean_up(&mut self, keep: i32, days: i32, keep_shells: bool, optimise: bool) {
        let (Ok(keep), Ok(days)) = (u32::try_from(keep), u32::try_from(days)) else {
            self.hub.log_error(format!(
                "Cannot clean up: keep {keep} and {days} days must not be negative"
            ));
            return;
        };

        let request = CleanupRequest {
            retention: Retention { keep, days },
            shells: dev_shells(keep_shells),
            optimise: if optimise {
                Optimise::Run
            } else {
                Optimise::Skip
            },
        };

        let result = cleanup::clean_up(&self.hub, request)
            .inspect(|()| log::info!("clean-up started: {request:?}"));

        self.run_started(result);
        self.state_changed();
    }

    #[qslot]
    pub fn build_image(&mut self, host: String, format: String) {
        let result = images::build_image(
            &self.hub,
            Some(host.as_str()).filter(|host| !host.is_empty()),
            format,
        )
        .inspect(|()| log::info!("image build of {host:?} started"));

        self.run_started(result);
        self.state_changed();
    }

    #[qslot]
    pub fn start_vm(&mut self, host: String) {
        let result = vm::start(
            &self.hub,
            Some(host.as_str()).filter(|host| !host.is_empty()),
        );

        self.run_started(result);
        self.state_changed();
    }
}
