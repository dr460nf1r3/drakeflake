use drakeflake_render::{NixValue, render_attr_name, render_list};
use drakeflake_state::{FlakeModule, ManagedState};

use crate::layout::ModuleKind;
use crate::module::{Body, Setting};
use crate::option::{Lines, RenderedValue};

const SHARED_MODULES: [&str; 2] = ["home-manager", "sharedModules"];

/// A module of Home Manager is no module of the system, so it goes to its users.
pub fn import_modules(state: &ManagedState, target: ModuleKind, entry: &mut Body) {
    let (home, system): (Vec<&FlakeModule>, Vec<&FlakeModule>) = state
        .flake_modules
        .iter()
        .partition(|module| target == ModuleKind::System && module.kind().is_home());

    entry.takes_inputs = !state.flake_modules.is_empty();
    entry
        .modules
        .extend(system.into_iter().map(module_expression));

    if !home.is_empty() {
        let modules: Vec<NixValue> = home
            .into_iter()
            .map(|module| NixValue::Raw(module_expression(module)))
            .collect();

        entry.shared.push(Setting {
            path: SHARED_MODULES.map(str::to_owned).to_vec(),
            value: RenderedValue {
                text: render_list(&modules),
                lines: Lines::Indented,
            },
        });
    }
}

/// How a file that gets `inputs` names the module.
#[must_use = "only builds the text"]
pub fn module_expression(module: &FlakeModule) -> String {
    format!(
        "inputs.{}.{}.{}",
        render_attr_name(module.input()),
        module.kind(),
        render_attr_name(module.name())
    )
}

#[cfg(test)]
mod tests;
