mod batch;
mod caches;
mod check;
mod customised;
mod entries;
mod impact;
mod json;
mod more_rows;
mod persist;
mod preview;
mod rows;
mod scope;
mod sources;
mod state;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use check::{Check, CheckState};
use drakeflake_file::{Allowance, SettingName, StagedChanges};
use drakeflake_render::{OptionName, SpecialisationName};
use drakeflake_state::{Customisation, ManagedOption, ManagedState};
use drakeflake_validate::{OptionType, parse_input};
pub(super) use entries::risk_of;
use qtbridge::qobject;
use rows::ChangeRow;
use serde_json::{Value, json};
use state::ManagedRead;

use crate::hub::Hub;
use crate::models::count_i32;
use crate::models::vec_model::{handle_all, vec_list_model};

#[derive(Default)]
pub struct ChangeModel {
    hub: Arc<Hub>,
    managed: ManagedState,
    managed_read: ManagedRead,
    changes: StagedChanges,
    saved: StagedChanges,
    /// What the last `clear` dropped, for its undo.
    cleared: Option<StagedChanges>,
    checks: HashMap<SettingName, Check>,
    rows: Vec<ChangeRow>,
    /// The file these edits are kept in. Unknown until the saved edits are restored, since a save
    /// before that would overwrite them.
    draft: Option<PathBuf>,
    revision: i32,
    impact: impact::Check,
}

vec_list_model!(ChangeModel, ChangeRow, rows, notify = changed);

impl ChangeModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }
}

#[qobject(Base = QListModel)]
impl ChangeModel {
    qproperty!("count", Read = row_count, Notify = changed);
    qproperty!("managed_count", Read = managed_count, Notify = changed);
    qproperty!("error", Read = error, Notify = changed);
    qproperty!("ready", Read = ready, Notify = changed);
    qproperty!("revision", Read = revision, Notify = changed);
    qproperty!("checks_pending", Read = checks_pending, Notify = changed);
    qproperty!("checks_failed", Read = checks_failed, Notify = changed);
    qproperty!("impact", Read = impact, Notify = changed);

    pub fn checks_pending(&self) -> i32 {
        count_i32(self.count_pending())
    }

    pub fn checks_failed(&self) -> i32 {
        count_i32(self.count_failed())
    }

    pub fn row_count(&self) -> i32 {
        count_i32(self.rows.len())
    }

    pub fn managed_count(&self) -> i32 {
        count_i32(self.managed.len())
    }

    pub fn error(&self) -> String {
        match &self.managed_read {
            ManagedRead::Failed(error) => error.clone(),
            ManagedRead::Pending | ManagedRead::Done => String::new(),
        }
    }

    pub const fn ready(&self) -> bool {
        matches!(self.managed_read, ManagedRead::Done)
    }

    pub const fn revision(&self) -> i32 {
        self.revision
    }

    pub fn impact(&self) -> Value {
        self.impact_value()
    }

    #[qsignal]
    fn changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().changes.take();
        log::debug!("changes mailbox: {} messages", messages.len());

        if handle_all(self, messages, Self::handle) {
            self.normalize();
            self.refresh();
        }
    }

    #[qslot]
    #[expect(clippy::unused_self, reason = "qtbridge slots are methods")]
    pub fn validate(&self, type_name: String, input: String) -> String {
        parse_input(&OptionType::from(type_name.as_str()), &input)
            .err()
            .map_or_else(String::new, |error| error.to_string())
    }

    #[qslot]
    pub fn stage_option(&mut self, name: String, type_name: String, input: String) -> String {
        self.stage_setting(name, type_name, input, Value::Null)
    }

    #[qslot]
    pub fn stage_setting(
        &mut self,
        name: String,
        type_name: String,
        input: String,
        settings: Value,
    ) -> String {
        self.stage(
            name.into(),
            ManagedOption::typed(type_name, input),
            &settings,
        )
    }

    #[qslot]
    pub fn stage_reset(&mut self, name: String) {
        self.reset_in(name.into(), None);
    }

    #[qslot]
    pub fn stage_reset_in(&mut self, name: String, specialisation: String) {
        self.scoped(&specialisation, |model, scope| {
            model.reset_in(name.into(), scope);
            String::new()
        });
    }

    /// Moves a generated option to its new name, with the same value, priority and host.
    #[qslot]
    pub fn stage_rename(&mut self, from: String, to: String) -> String {
        self.rename(from, to)
    }

    #[qslot]
    pub fn stage_package(&mut self, attr: String, add: bool) -> String {
        self.package_in(&attr, add, "")
    }

    #[qslot]
    pub fn stage_package_in(&mut self, attr: String, add: bool, place: String) -> String {
        self.package_in(&attr, add, &place)
    }

    /// Lets nixpkgs build an unfree package, by its name or `*` for all of them.
    #[qslot]
    pub fn stage_unfree(&mut self, name: String, mergeable: bool) {
        self.allow(if name == drakeflake_state::EVERY_UNFREE {
            Allowance::EveryUnfree
        } else {
            Allowance::Unfree {
                pname: name,
                mergeable,
            }
        });
    }

    #[qslot]
    pub fn stage_insecure(&mut self, name: String) {
        self.allow(Allowance::Insecure(name));
    }

    #[qslot]
    pub fn stage_allowance_removal(&mut self, name: String) {
        self.changes.stage_allowance_removal(&name, &self.managed);
        self.refresh();
    }

    #[qslot]
    pub fn unstage(&mut self, key: String) {
        self.drop_change(&key);
    }

    #[qslot]
    pub fn clear(&mut self) {
        self.drop_all();
    }

    /// Edits staged since the clear win over the restored ones.
    #[qslot]
    pub fn restore_cleared(&mut self) {
        if let Some(changes) = self.cleared.take() {
            self.merge_staged(changes);
            self.refresh();
        }
    }

    #[qslot]
    pub fn check_status(&self, name: String) -> String {
        self.check_of(&OptionName::from(name).into())
            .map(ToString::to_string)
            .unwrap_or_default()
    }

    #[qslot]
    pub fn check_message(&self, name: String) -> String {
        self.check_of(&OptionName::from(name).into())
            .map(CheckState::message)
            .unwrap_or_default()
    }

    #[qslot]
    pub fn option_state(&self, name: String) -> String {
        self.changes
            .option_state(&name.into(), &self.managed)
            .as_str()
            .to_owned()
    }

    #[qslot]
    pub fn staged_input(&self, name: String) -> String {
        self.changes
            .current_option(&name.into(), &self.managed)
            .map(json::editor_text)
            .unwrap_or_default()
    }

    #[qslot]
    pub fn staged_settings(&self, name: String) -> Value {
        self.changes
            .current_option(&name.into(), &self.managed)
            .map_or_else(|| json!({}), json::settings_value)
    }

    #[qslot]
    #[expect(clippy::unused_self, reason = "qtbridge slots are methods")]
    pub fn priority_choices(&self, type_name: String, input: String, mode: String) -> Value {
        json::priority_choices_value(&type_name, &input, &mode)
    }

    #[qslot]
    pub fn host_scope_allowed(&self, name: String) -> bool {
        self.hub.capabilities().whole_system() && drakeflake_file::host_scope_allowed(&name)
    }

    #[qslot]
    #[expect(clippy::unused_self, reason = "qtbridge slots are methods")]
    pub fn validate_expression(&self, input: String) -> String {
        drakeflake_validate::parse_expression(&input)
            .err()
            .map_or_else(String::new, |error| error.to_string())
    }

    #[qslot]
    pub fn package_state(&self, attr: String) -> String {
        self.changes
            .package_state(&attr.into(), &self.managed)
            .as_str()
            .to_owned()
    }

    /// What the configuration, or the named specialisation, holds for one option.
    #[qslot]
    pub fn setting(&self, name: String, specialisation: String) -> Value {
        self.setting_value(name.into(), &specialisation)
    }

    /// Empty, `package` or `overlay` with the staged changes.
    #[qslot]
    pub fn customised(&self, attr: String) -> String {
        self.scope_of(&attr.into()).to_owned()
    }

    /// Each specialisation and user with the state of this package there.
    #[qslot]
    pub fn package_states(&self, attr: String) -> Value {
        self.package_scopes(&attr.into())
    }

    #[qslot]
    pub fn specialisations(&self) -> Value {
        json!(self.known_specialisations())
    }

    /// Empty for a name NixOS and the file accept, otherwise the reason.
    #[qslot]
    #[expect(clippy::unused_self, reason = "qtbridge slots are methods")]
    pub fn check_specialisation(&self, name: String) -> String {
        name.parse::<SpecialisationName>()
            .err()
            .map_or_else(String::new, |error| error.to_string())
    }

    #[qslot]
    pub fn managed_list(&self) -> Value {
        self.managed_rows()
    }

    #[qslot]
    pub fn source_list(&self) -> Value {
        self.source_rows()
    }

    /// The entries of `parent` that are saved or staged here.
    #[qslot]
    pub fn entries(&self, parent: String) -> Value {
        self.entry_rows(&parent)
    }

    #[qslot]
    pub fn entry_options(&self, entry: String, specialisation: String) -> Value {
        self.options_of(&entry, &specialisation)
    }

    /// Makes the entry exist without setting anything of it.
    #[qslot]
    pub fn stage_entry(&mut self, entry: String, host: String, specialisation: String) -> String {
        self.stage_empty(entry.into(), &host, &specialisation)
    }

    /// In every specialisation too.
    #[qslot]
    pub fn remove_entry(&mut self, entry: String) {
        self.drop_entry(&entry);
    }

    #[qslot]
    pub fn unstage_entry(&mut self, entry: String) {
        self.keep_entry(&entry);
    }

    #[qslot]
    pub fn stage_module_removal(&mut self, path: String) {
        self.stage_removal_of(&path);
        self.refresh();
    }

    /// Returns why nothing started, or an empty text.
    #[qslot]
    pub fn check_impact(&mut self) -> String {
        let refused = self.start_impact();
        self.refresh();
        refused
    }

    #[qslot]
    pub fn stage_uncustomised(&mut self, attr: String) {
        self.stage_custom(&attr.into(), Customisation::default());
        self.refresh();
    }

    #[qslot]
    pub fn stage_flake_module_removal(&mut self, module: String) {
        self.stage_flake_module_removal_of(&module);
        self.refresh();
    }

    /// Empty once the cache and its keys are staged, otherwise the reason.
    #[qslot]
    pub fn stage_cache(&mut self, address: String, keys: String) -> String {
        self.add_cache(&address, &keys).err().unwrap_or_default()
    }

    #[qslot]
    pub fn preview(&self) -> String {
        preview::render(&self.hub, &self.plan())
    }
}
