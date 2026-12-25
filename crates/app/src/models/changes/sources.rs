use drakeflake_file::EntryChange;
use drakeflake_state::{FlakeModule, ModulePath, Origin};
use serde_json::{Value, json};

use super::ChangeModel;
use crate::hub::pins::Pinned;

impl ChangeModel {
    pub(super) fn stage_from_source(&mut self, change: Pinned) {
        match change {
            Pinned::Package(attr, package, pin) => {
                if let Err(error) =
                    self.changes
                        .stage_pinned(attr.as_str(), package, pin, &self.managed)
                {
                    log::warn!("not staging package {attr}: {error}");
                }
            }
            Pinned::Module(path, pin) => self.changes.stage_module(path, pin, &self.managed),
            Pinned::Update(origin, pin) => self.changes.stage_update(origin, pin, &self.managed),
        }
    }

    pub(super) fn stage_removal_of(&mut self, path: &str) {
        match path.parse::<ModulePath>() {
            Ok(path) => self.changes.stage_module_removal(path, &self.managed),
            Err(error) => log::warn!("ignoring the module {path:?}: {error}"),
        }
    }

    pub(super) fn stage_flake_modules(&mut self, modules: Vec<FlakeModule>) {
        for module in modules {
            self.changes
                .stage_flake_module(module, EntryChange::Add, &self.managed);
        }
    }

    pub(super) fn stage_flake_module_removal_of(&mut self, module: &str) {
        match module.parse::<FlakeModule>() {
            Ok(module) => {
                self.changes
                    .stage_flake_module(module, EntryChange::Remove, &self.managed);
            }
            Err(error) => log::warn!("ignoring the module {module}: {error}"),
        }
    }

    /// Everything the generated file takes from another source once the staged changes are saved.
    pub(super) fn source_rows(&self) -> Value {
        let plan = self.plan();

        plan.sources
            .iter()
            .map(|(origin, pin)| {
                let packages: Vec<Value> = plan
                    .pinned
                    .iter()
                    .filter(|(_, package)| package.from == *origin)
                    .map(|(attr, package)| json!({"name": attr, "note": package.note}))
                    .collect();

                let hardware = *origin == Origin::Hardware;
                let modules = plan.modules.iter().filter(|_| hardware);

                json!({
                    "key": origin,
                    "label": origin.label(),
                    "rev": pin.rev,
                    "date": pin.date,
                    "url": format!("https://github.com/{}/commit/{}", origin.repository(), pin.rev),
                    "fixed": matches!(origin, Origin::Revision(_)),
                    "packages": packages,
                    "modules": modules.collect::<Vec<_>>(),
                })
            })
            .collect()
    }
}
