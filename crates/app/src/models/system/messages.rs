use super::SystemModel;
use super::home::HomeCheck;
use crate::hub::{CacheUse, SystemMsg, target};
use crate::models::relay::SystemNote;

impl SystemModel {
    pub(super) fn drain_mail(&mut self) {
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

    pub(super) fn handle(&mut self, message: SystemMsg) {
        match message {
            // Queued before a switch, so it is about the target that was left.
            SystemMsg::Target(info) if !self.hub.is_current(info.generation) => {}
            SystemMsg::TargetError {
                generation,
                flake: _,
                hosts: _,
                error: _,
            } if !self.hub.is_current(generation) => {}
            SystemMsg::Target(info) => self.on_target(info),
            SystemMsg::TargetError {
                generation: _,
                flake,
                hosts,
                error,
            } => self.on_target_error(flake, hosts, error),
            SystemMsg::Running(operation) => self.run.mark_running(operation),
            SystemMsg::Finished {
                outcome,
                backup,
                commit,
            } => self.run.finished(outcome, backup, commit),
            SystemMsg::Activities(list) => self.activities = list,
            SystemMsg::Warnings(list) => {
                if log::log_enabled!(log::Level::Debug) {
                    let ids: Vec<&str> = list.iter().map(|warning| warning.id.as_str()).collect();
                    log::debug!("warnings: {ids:?}");
                }

                self.warnings = list;
            }
            SystemMsg::Unapplied(unapplied) => self.unapplied = unapplied,
            SystemMsg::HomeUsers {
                users,
                selected,
                error,
            } => {
                log::debug!("home manager users {users:?}, selected {selected:?}");
                self.home_users = users.into_iter().map(String::from).collect();
                self.home_user = selected.map(String::from);
                self.home_check = HomeCheck::from(error);
            }
            SystemMsg::GuardWaits(until) => self.run.wait_for_answer(until),
            SystemMsg::AsksPassword(asks) => self.run.ask_password(asks),
            SystemMsg::Stopped(stop) => self.run.stopped(stop),
            SystemMsg::LockUpdated => self.run.lock_was_updated(),
            SystemMsg::CheckUi => self.check_ui(),
        }
    }

    pub(super) fn handle_note(&mut self, note: SystemNote) {
        match note {
            SystemNote::TargetSelected => self.load_selected(),
            SystemNote::Reload => self.reload_target(CacheUse::Reuse),
            SystemNote::LayoutChanged => {
                if self.target.is_ready() {
                    target::set_managed(
                        &self.hub,
                        self.target.managed_setting().map(str::to_owned),
                        self.target.hosts().to_vec(),
                    );
                }
            }
        }
    }

    pub fn check_ui(&self) {
        if self.ui_ready {
            return;
        }

        // Source-tree runs outside the dev shell have no QML modules.
        let hint = if std::env::var_os("DRAKEFLAKE_QML_DIR").is_none()
            && std::env::var_os("QML_IMPORT_PATH").is_none()
            && std::env::var_os("QML2_IMPORT_PATH").is_none()
        {
            " (QML errors above. Run inside nix develop (start-dev) or set QML_IMPORT_PATH)"
        } else {
            " (QML errors above. Set QT_FORCE_STDERR_LOGGING=1 to see them)"
        };

        crate::fail_startup("the user interface failed to load", Some(hint), 2);
    }
}
