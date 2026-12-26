use drakeflake_file::ChangeKey;
use drakeflake_render::OptionName;
use drakeflake_state::ManagedState;

use super::ChangeModel;
use super::check::CheckState;
use super::json::editor_text;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) enum ManagedRead {
    #[default]
    Pending,
    Done,
    Failed(String),
}

impl ManagedRead {
    pub(super) fn error(&self) -> String {
        match self {
            Self::Failed(error) => error.clone(),
            Self::Pending | Self::Done => String::new(),
        }
    }
}

impl ChangeModel {
    pub(super) fn check_text(&self, name: String, text: fn(&CheckState) -> String) -> String {
        self.check_of(&OptionName::from(name).into())
            .map(text)
            .unwrap_or_default()
    }

    pub(super) fn input_of(&self, name: String) -> String {
        self.changes
            .current_option(&name.into(), &self.managed)
            .map(editor_text)
            .unwrap_or_default()
    }

    pub(super) fn plan(&self) -> ManagedState {
        self.changes.plan(&self.managed)
    }

    pub(super) fn normalize(&mut self) {
        // An unread file looks empty, and every reset and removal would be dropped.
        if self.managed_read == ManagedRead::Done {
            self.changes.normalize(&self.managed);
        }

        let changes = &self.changes;
        self.checks.retain(|setting, check| {
            changes
                .of(setting.specialisation.as_ref())
                .staged_option(&setting.option)
                .is_some_and(|option| drakeflake_file::check_key(option) == check.input)
        });
    }

    pub(super) fn rename(&mut self, from: String, to: String) -> String {
        let settings = self.staged_settings(from.clone());

        let Some(option) = self
            .changes
            .current_option(&from.as_str().into(), &self.managed)
            .cloned()
        else {
            return format!("{from} is not in the generated file.");
        };

        let error = self.stage_setting(to, option.type_name, option.input, settings);

        if error.is_empty() {
            self.stage_reset(from);
        }

        error
    }

    pub(super) fn drop_change(&mut self, key: &str) {
        if let Ok(parsed) = key.parse::<ChangeKey>() {
            self.changes.unstage(&parsed);
            log::debug!("unstaged {key}");
        } else {
            log::warn!("ignoring unknown change key {key:?}");
        }

        self.normalize();
        self.refresh();
    }

    pub(super) fn drop_all(&mut self) {
        log::info!(
            "unstaged all: {} options, {} packages",
            self.changes.options().len(),
            self.changes.packages().len()
        );
        self.cleared = Some(self.changes.clone());
        self.changes.clear();
        self.normalize();
        self.refresh();
    }
}
