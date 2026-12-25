use drakeflake_file::SettingName;
use drakeflake_render::{OptionName, render_string};
use drakeflake_state::{InputMode, ManagedOption};

use super::ChangeModel;
use super::json::settings_value;
use crate::models::secrets::{SecretName, used_secret};

impl ChangeModel {
    /// Another page checked these already, so nothing is refused here that it could show.
    pub(super) fn stage_all(&mut self, settings: Vec<(OptionName, Option<ManagedOption>)>) {
        for (name, value) in settings {
            let Some(option) = value else {
                self.reset_in(name, None);
                continue;
            };

            let chosen = settings_value(&option);
            let refused = self.stage(name.clone(), option, &chosen);

            if !refused.is_empty() {
                log::warn!("{name} was not staged: {refused}");
            }
        }
    }

    /// A secret the evaluated system does not have yet has no path to check, so a text stands for it.
    pub(super) fn stand_in(&self, setting: &SettingName) -> Option<String> {
        let option = self
            .changes
            .of(setting.specialisation.as_ref())
            .staged_option(&setting.option)
            .filter(|option| option.mode == InputMode::Expression)?;

        let name = used_secret(&option.input)?;
        let path = render_string(&format!("/run/secrets/{name}"));
        let secret = SecretName::new(None, &name);

        self.plan()
            .options
            .keys()
            .any(|planned| SecretName::of(planned).is_some_and(|(owner, _)| owner == secret))
            .then_some(path)
    }
}
