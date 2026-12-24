use drakeflake_file::{ChangeKey, ModuleChange, OptionChange, PackageChange};
use drakeflake_render::{OptionName, PackageAttr};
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
        let options = self
            .changes
            .options()
            .iter()
            .map(|(name, staged)| self.option_row(name, staged));

        let packages = self.changes.packages().iter().map(|(attr, staged)| {
            let (action, after, note) = match staged {
                PackageChange::Add => ("add", String::new(), ""),
                PackageChange::Remove => ("remove", String::new(), ""),
                PackageChange::Take(package) => {
                    ("take", package.from.label(), package.note.as_str())
                }
            };

            ChangeRow {
                key: ChangeKey::Package(attr.clone()).to_string(),
                kind: "package".to_owned(),
                name: attr.to_string(),
                change_type: action.to_owned(),
                before: self.source_of(attr),
                after,
                note: note.to_owned(),
                ..ChangeRow::default()
            }
        });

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

        options
            .chain(packages)
            .chain(modules)
            .chain(sources)
            .collect()
    }

    /// The label of the source a saved package comes from. Empty for the nixpkgs of the system.
    fn source_of(&self, attr: &PackageAttr) -> String {
        self.managed
            .pinned
            .get(attr)
            .map(|package| package.from.label())
            .unwrap_or_default()
    }

    fn option_row(&self, name: &OptionName, staged: &OptionChange) -> ChangeRow {
        let (action, after, option) = match staged {
            OptionChange::Set(option) => {
                ("set", one_line(&option.input, VALUE_WIDTH), Some(option))
            }
            OptionChange::Reset => ("reset", String::new(), None),
        };

        let check = self.check_of(name);

        ChangeRow {
            key: ChangeKey::Option(name.clone()).to_string(),
            kind: "option".to_owned(),
            name: name.to_string(),
            change_type: action.to_owned(),
            before: self
                .managed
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
        }
    }

    pub(super) fn managed_rows(&self) -> Value {
        let options = self
            .managed
            .options
            .iter()
            .map(|(name, option)| ManagedRow {
                kind: "option",
                name: name.as_str(),
                value: one_line(&option.input, VALUE_WIDTH),
            });

        let packages = self.managed.packages.iter().map(|attr| ManagedRow {
            kind: "package",
            name: attr.as_str(),
            value: String::new(),
        });

        let pinned = self
            .managed
            .pinned
            .iter()
            .map(|(attr, package)| ManagedRow {
                kind: "package",
                name: attr.as_str(),
                value: package.from.label(),
            });

        let modules = self.managed.modules.iter().map(|path| ManagedRow {
            kind: "module",
            name: path.as_str(),
            value: String::new(),
        });

        let rows: Vec<ManagedRow<'_>> = options
            .chain(packages)
            .chain(pinned)
            .chain(modules)
            .collect();

        json!(rows)
    }
}
