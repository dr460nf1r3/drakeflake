use std::borrow::Cow;

use drakeflake_file::{
    ChangeKey, EntryChange, ManagedOptionExt, OptionChange, PackageChange, SettingName,
};
use drakeflake_render::{OptionName, PackageAttr, SpecialisationName};
use drakeflake_state::ManagedState;
use qtbridge::QModelItem;
use serde::Serialize;
use serde_json::{Value, json};

use super::ChangeModel;
use super::check::CheckState;
use super::more_rows::{action, exception_rows, managed_exceptions, managed_users, user_rows};
use crate::hub::persistence::PersistenceMsg;
use crate::hub::recipes::RecipesMsg;
use crate::models::{one_line, replace_rows};

const VALUE_WIDTH: usize = 300;

#[derive(Serialize)]
pub(super) struct ManagedRow<'a> {
    pub kind: &'static str,
    pub name: Cow<'a, str>,
    pub value: String,
    pub specialisation: &'a str,
    /// Where a package is, also for a user.
    pub place: String,
    /// The value goes next to what other files set.
    pub adds: bool,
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
    pub user: String,
    /// The value joins what others set.
    pub adds: bool,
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
            saved: Box::new(self.managed.clone()),
            plan: Box::new(plan),
        });

        self.hub
            .mail()
            .recipes
            .post(RecipesMsg::Changed(Box::new(self.managed.clone())));
    }

    pub(super) fn build_rows(&self) -> Vec<ChangeRow> {
        let inner = self
            .changes
            .specialisations()
            .keys()
            .flat_map(|name| self.scope_rows(Some(name)));

        self.scope_rows(None)
            .chain(self.source_change_rows())
            .chain(self.customised_rows())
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
                key: ChangeKey::Package(attr.clone()).within(scope).to_string(),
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

        options.chain(packages).chain(user_rows(changes, scope))
    }

    /// These exist only in the configuration itself.
    fn source_change_rows(&self) -> impl Iterator<Item = ChangeRow> + '_ {
        let modules = self.changes.modules().iter().map(|(path, staged)| {
            module_row("module", path, &ChangeKey::Module(path.clone()), *staged)
        });

        let flake_modules = self.changes.flake_modules().iter().map(|(module, staged)| {
            let key = ChangeKey::FlakeModule(module.clone());
            module_row("flake-module", module, &key, *staged)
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

        modules
            .chain(flake_modules)
            .chain(sources)
            .chain(exception_rows(&self.changes))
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
            key: ChangeKey::Option(name.clone()).within(scope).to_string(),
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
            user: String::new(),
            adds: option.is_some_and(ManagedOptionExt::adds),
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
                name: attr.as_str().into(),
                value: package.from.label(),
                specialisation: "",
                place: String::new(),
                adds: false,
            });

        let modules = self.managed.modules.iter().map(|path| ManagedRow {
            kind: "module",
            name: path.as_str().into(),
            value: String::new(),
            specialisation: "",
            place: String::new(),
            adds: false,
        });

        let flake_modules = self.managed.flake_modules.iter().map(|module| ManagedRow {
            kind: "flake-module",
            name: module.to_string().into(),
            value: String::new(),
            specialisation: "",
            place: String::new(),
            adds: false,
        });

        let rows: Vec<ManagedRow<'_>> = managed_in("", &self.managed)
            .chain(pinned)
            .chain(modules)
            .chain(flake_modules)
            .chain(managed_exceptions(&self.managed))
            .chain(self.managed_customised())
            .chain(inner)
            .collect();

        json!(rows)
    }
}

fn module_row(kind: &str, name: &impl ToString, key: &ChangeKey, staged: EntryChange) -> ChangeRow {
    ChangeRow {
        key: key.to_string(),
        kind: kind.to_owned(),
        name: name.to_string(),
        change_type: action(staged).to_owned(),
        ..ChangeRow::default()
    }
}

fn managed_in<'a>(
    specialisation: &'a str,
    state: &'a ManagedState,
) -> impl Iterator<Item = ManagedRow<'a>> {
    let options = state.options.iter().map(move |(name, option)| ManagedRow {
        kind: "option",
        name: name.as_str().into(),
        value: one_line(&option.input, VALUE_WIDTH),
        specialisation,
        place: specialisation.to_owned(),
        adds: option.adds(),
    });

    let packages = state.packages.iter().map(move |attr| ManagedRow {
        kind: "package",
        name: attr.as_str().into(),
        value: String::new(),
        specialisation,
        place: specialisation.to_owned(),
        adds: false,
    });

    options
        .chain(packages)
        .chain(managed_users(specialisation, state))
}

/// The label of the source a saved package comes from. Empty for the nixpkgs of the system.
fn source_of(managed: &ManagedState, attr: &PackageAttr) -> String {
    managed
        .pinned
        .get(attr)
        .map(|package| package.from.label())
        .unwrap_or_default()
}
