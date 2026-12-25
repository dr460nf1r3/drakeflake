use std::collections::BTreeMap;

use drakeflake_state::{FlakeModule, ManagedState};
use serde::Serializer;
use serde_json::Value;

use super::change::EntryChange;
use super::changes::StagedChanges;
use super::more_packages::keep_entries;
use super::persist::parse_field;

impl StagedChanges {
    #[must_use = "only reads the state"]
    pub const fn flake_modules(&self) -> &BTreeMap<FlakeModule, EntryChange> {
        &self.flake_modules
    }

    pub fn stage_flake_module(
        &mut self,
        module: FlakeModule,
        change: EntryChange,
        managed: &ManagedState,
    ) {
        self.flake_modules.insert(module, change);
        keep_entries(&mut self.flake_modules, &managed.flake_modules);
    }

    /// Without the input, its modules would break the configuration.
    pub fn drop_input(&mut self, input: &str) {
        self.flake_modules
            .retain(|module, _| module.input() != input);
    }
}

/// The keys of a JSON object are text, and the state line keeps a module as an object.
pub fn by_text<Ser>(
    modules: &BTreeMap<FlakeModule, EntryChange>,
    serializer: Ser,
) -> Result<Ser::Ok, Ser::Error>
where
    Ser: Serializer,
{
    serializer.collect_map(
        modules
            .iter()
            .map(|(module, change)| (module.to_string(), change)),
    )
}

pub fn parse(saved: &Value) -> BTreeMap<FlakeModule, EntryChange> {
    parse_field::<String, EntryChange>(saved, "flake_modules")
        .into_iter()
        .filter_map(|(text, change)| match text.parse() {
            Ok(module) => Some((module, change)),
            Err(error) => {
                log::warn!("ignoring the staged module {text}: {error}");
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
