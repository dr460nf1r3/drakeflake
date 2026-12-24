use drakeflake_file::{ChangeKey, ModuleChange, OptionChange, PackageChange, SettingName};
use drakeflake_plan::ManagedState;
use drakeflake_render::{OptionName, PackageAttr, SpecialisationName};
use qtbridge::QModelItem;
use serde::Serialize;
use serde_json::{Value, json};

use super::ChangeModel;
use super::check::CheckState;
use crate::hub::persistence::PersistenceMsg;
use crate::models::{one_line, replace_rows};

const VALUE_WIDTH: usize = 80;

#[derive(Serialize)]
struct ManagedRow<'a> {
    kind: &'static str,
    name: &'a str,
    value: String,
    specialisation: &'a str,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, QModelItem)]
pub struct ChangeRow {
    pub key: String,
    pub kind: String,
    pub name: String,
    pub change_type: String,
    pub before: String,
    pub after: String,
    pub check: String,
    pub check_message: String,
    pub priority: String,
    pub mode: String,
    pub host: String,
    pub note: String,
    pub specialisation: String,
}

impl ChangeModel {
    pub(super) fn refresh(&mut self) {
        self.persist();
        self.publish_plan();
        let rows = self.build_rows();

        log::debug!("changes list: {} rows", rows.len());
        replace_rows(self, rows);
        self.hub
            .set_unsaved_changes(usize::try_from(self.row_count()).unwrap_or_default());

        crate::macos::window::set_dock_badge(self.row_count());
        self.bump();
    }

    /// Apply and the Impermanence page read the plan from here, never from QML.
    fn publish_plan(&self) {
        let plan = self.plan();
        self.hub.set_staged_plan(plan.clone());
        self.hub.mail().persistence.post(PersistenceMsg::Changes {
            saved: self.managed.clone(),
            plan,
        });
    }

    pub(super) fn build_rows(&self) -> Vec<ChangeRow> {
        let inner = self
            .changes
            .specialisations()
            .keys()
            .flat_map(|name| self.scope_rows(Some(name)));

        self.scope_rows(None)
            .chain(self.source_change_rows())
            .chain(inner)
            .collect()
    }

    fn scope_rows<'a>(
        &'a self,
        scope: Option<&'a SpecialisationName>,
    ) -> impl Iterator<Item = ChangeRow> + 'a {
        let changes = self.changes.of(scope);
        let options = changes
            .options()
            .iter()
            .map(move |(name, staged)| self.option_row(name, staged, scope));

        let packages = changes.packages().iter().map(move |(attr, staged)| {
            let (action, after, note) = match staged {
                PackageChange::Add => ("add", String::new(), ""),
                PackageChange::Remove => ("remove", String::new(), ""),
                PackageChange::Take(package) => {
                    ("take", package.from.label(), package.note.as_str())
                }
            };

            ChangeRow {
                key: key_in(scope, ChangeKey::Package(attr.clone())),
                kind: "package".to_owned(),
                name: attr.to_string(),
                change_type: action.to_owned(),
                before: source_of(self.managed.of(scope), attr),
                after,
                note: note.to_owned(),
                specialisation: scope.map(ToString::to_string).unwrap_or_default(),
                ..ChangeRow::default()
            }
        });

        options.chain(packages)
    }

    /// These exist only in the configuration itself.
    fn source_change_rows(&self) -> impl Iterator<Item = ChangeRow> + '_ {
        let modules = self.changes.modules().iter().map(|(path, staged)| {
            let action = match staged {
                ModuleChange::Add => "add",
                ModuleChange::Remove => "remove",
            };

            ChangeRow {
                key: ChangeKey::Module(path.clone()).to_string(),
                kind: "module".to_owned(),
                name: path.to_string(),
                change_type: action.to_owned(),
                ..ChangeRow::default()
            }
        });

        // A source used for the first time shows as its packages.
        let sources = self.changes.sources().iter().filter_map(|(origin, pin)| {
            let before = self.managed.sources.get(origin)?;

            Some(ChangeRow {
                key: ChangeKey::Source(origin.clone()).to_string(),
                kind: "source".to_owned(),
                name: origin.label(),
                change_type: "update".to_owned(),
                before: before.rev.short().to_owned(),
                after: pin.rev.short().to_owned(),
                ..ChangeRow::default()
            })
        });

        modules.chain(sources)
    }

    fn option_row(
        &self,
        name: &OptionName,
        staged: &OptionChange,
        scope: Option<&SpecialisationName>,
    ) -> ChangeRow {
        let (action, after, option) = match staged {
            OptionChange::Set(option) => {
                ("set", one_line(&option.input, VALUE_WIDTH), Some(option))
            }
            OptionChange::Reset => ("reset", String::new(), None),
        };

        let check = self.check_of(&SettingName {
            specialisation: scope.cloned(),
            option: name.clone(),
        });

        ChangeRow {
            key: key_in(scope, ChangeKey::Option(name.clone())),
            kind: "option".to_owned(),
            name: name.to_string(),
            change_type: action.to_owned(),
            before: self
                .managed
                .of(scope)
                .options
                .get(name)
                .map(|saved| one_line(&saved.input, VALUE_WIDTH))
                .unwrap_or_default(),
            after,
            check: check.map(ToString::to_string).unwrap_or_default(),
            check_message: check.map(CheckState::message).unwrap_or_default(),
            priority: option
                .and_then(|option| option.priority)
                .map(|priority| priority.to_string())
                .unwrap_or_default(),
            mode: option
                .map(|option| option.mode.to_string())
                .unwrap_or_default(),
            host: option
                .and_then(|option| option.host.as_ref())
                .map(ToString::to_string)
                .unwrap_or_default(),
            note: String::new(),
            specialisation: scope.map(ToString::to_string).unwrap_or_default(),
        }
    }

    pub(super) fn managed_rows(&self) -> Value {
        let inner = self
            .managed
            .specialisations
            .iter()
            .flat_map(|(name, state)| managed_in(name.as_str(), state));

        let pinned = self
            .managed
            .pinned
            .iter()
            .map(|(attr, package)| ManagedRow {
                kind: "package",
                name: attr.as_str(),
                value: package.from.label(),
                specialisation: "",
            });

        let modules = self.managed.modules.iter().map(|path| ManagedRow {
            kind: "module",
            name: path.as_str(),
            value: String::new(),
            specialisation: "",
        });

        let rows: Vec<ManagedRow<'_>> = managed_in("", &self.managed)
            .chain(pinned)
            .chain(modules)
            .chain(inner)
            .collect();

        json!(rows)
    }
}

fn managed_in<'a>(
    specialisation: &'a str,
    state: &'a ManagedState,
) -> impl Iterator<Item = ManagedRow<'a>> {
    let options = state.options.iter().map(move |(name, option)| ManagedRow {
        kind: "option",
        name: name.as_str(),
        value: one_line(&option.input, VALUE_WIDTH),
        specialisation,
    });

    let packages = state.packages.iter().map(move |attr| ManagedRow {
        kind: "package",
        name: attr.as_str(),
        value: String::new(),
        specialisation,
    });

    options.chain(packages)
}

/// The label of the source a saved package comes from. Empty for the nixpkgs of the system.
fn source_of(managed: &ManagedState, attr: &PackageAttr) -> String {
    managed
        .pinned
        .get(attr)
        .map(|package| package.from.label())
        .unwrap_or_default()
}

fn key_in(scope: Option<&SpecialisationName>, key: ChangeKey) -> String {
    match scope {
        Some(name) => ChangeKey::In(name.clone(), Box::new(key)),
        None => key,
    }
    .to_string()
}
