use drakeflake_file::{ChangeKey, CustomChange};
use drakeflake_render::PackageAttr;
use drakeflake_state::{CustomScope, Customisation};

use super::ChangeModel;
use super::rows::{ChangeRow, ManagedRow};
use crate::models::customise::rows::argument_text;

impl ChangeModel {
    pub(super) fn stage_custom(&mut self, attr: &PackageAttr, custom: Customisation) {
        if let Err(error) = self.changes.stage_customised(attr, custom, &self.managed) {
            self.hub.log_error(format!(
                "The customised package {attr} is not staged: {error}"
            ));
        }
    }

    pub(super) fn scope_of(&self, attr: &PackageAttr) -> &'static str {
        self.hub
            .staged_plan()
            .customised
            .get(attr)
            .map_or("", |custom| scope(custom.scope))
    }

    pub(super) fn customised_rows(&self) -> impl Iterator<Item = ChangeRow> + '_ {
        self.changes.customised().iter().map(|(attr, staged)| {
            let (action, after, note) = match staged {
                CustomChange::Set(custom) => ("set", scope(custom.scope), summary(custom)),
                CustomChange::Remove => ("remove", "", String::new()),
            };

            ChangeRow {
                key: ChangeKey::Custom(attr.clone()).to_string(),
                kind: "customised".to_owned(),
                name: attr.to_string(),
                change_type: action.to_owned(),
                after: after.to_owned(),
                note,
                ..ChangeRow::default()
            }
        })
    }

    pub(super) fn managed_customised(&self) -> impl Iterator<Item = ManagedRow<'_>> {
        self.managed
            .customised
            .iter()
            .map(|(attr, custom)| ManagedRow {
                kind: "customised",
                name: attr.as_str().into(),
                value: summary(custom),
                specialisation: "",
                place: String::new(),
                adds: false,
            })
    }
}

const fn scope(scope: CustomScope) -> &'static str {
    match scope {
        CustomScope::Package => "package",
        CustomScope::Overlay => "overlay",
    }
}

fn summary(custom: &Customisation) -> String {
    let version = custom
        .source
        .iter()
        .map(|source| format!("version {}", source.version));

    let arguments = custom
        .arguments
        .iter()
        .map(|(name, value)| format!("{name} = {}", argument_text(value)));

    let dropped = custom
        .dropped_patches
        .iter()
        .map(|name| format!("without {name}"));

    let extras = custom
        .extras
        .iter()
        .map(|(extra, entries)| format!("{} + {}", extra.as_str(), entries.join(" ")));

    let patches = custom
        .patches
        .iter()
        .map(|patch| format!("with {}", patch.name));

    let tests = custom.skip_tests.then(|| "doCheck = false".to_owned());

    version
        .chain(arguments)
        .chain(dropped)
        .chain(extras)
        .chain(patches)
        .chain(tests)
        .collect::<Vec<_>>()
        .join(", ")
}
