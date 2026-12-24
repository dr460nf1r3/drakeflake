use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use drakeflake_plan::{ManagedOption, ManagedState, ModulePath, Origin, Pin, PinnedPackage};
use drakeflake_render::{OptionName, PackageAttr};
use serde_json::Value;

use super::change::{
    ChangeKey, ModuleChange, OptionChange, OptionState, PackageChange, PackageState,
};
use super::settings::{SettingsInput, StageError};
use crate::ManagedOptionExt as _;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckNeeded {
    pub key: String,
    /// `None` when the stored value cannot be rendered, so the check has nothing to evaluate.
    pub nix_value: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StagedChanges {
    pub(super) options: BTreeMap<OptionName, OptionChange>,
    pub(super) packages: BTreeMap<PackageAttr, PackageChange>,
    pub(super) modules: BTreeMap<ModulePath, ModuleChange>,
    pub(super) sources: BTreeMap<Origin, Pin>,
}

impl StagedChanges {
    #[must_use = "only reads the state"]
    pub const fn options(&self) -> &BTreeMap<OptionName, OptionChange> {
        &self.options
    }

    #[must_use = "only reads the state"]
    pub const fn packages(&self) -> &BTreeMap<PackageAttr, PackageChange> {
        &self.packages
    }

    #[must_use = "only reads the state"]
    pub const fn modules(&self) -> &BTreeMap<ModulePath, ModuleChange> {
        &self.modules
    }

    #[must_use = "only reads the state"]
    pub const fn sources(&self) -> &BTreeMap<Origin, Pin> {
        &self.sources
    }

    #[must_use = "only reads the state"]
    pub fn is_empty(&self) -> bool {
        self.options.is_empty()
            && self.packages.is_empty()
            && self.modules.is_empty()
            && self.sources.is_empty()
    }

    #[must_use = "only reads the state"]
    pub fn staged_option(&self, name: &OptionName) -> Option<&ManagedOption> {
        match self.options.get(name) {
            Some(OptionChange::Set(option)) => Some(option),
            Some(OptionChange::Reset) | None => None,
        }
    }

    #[must_use = "only reads the state"]
    pub fn current_option<'a>(
        &'a self,
        name: &OptionName,
        managed: &'a ManagedState,
    ) -> Option<&'a ManagedOption> {
        self.staged_option(name)
            .or_else(|| managed.options.get(name))
    }

    pub fn stage_option(
        &mut self,
        name: &OptionName,
        option: ManagedOption,
        settings: &Value,
        managed: &ManagedState,
    ) -> Result<Option<CheckNeeded>, StageError> {
        if name.as_str().is_empty() {
            return Err(StageError::NoOption);
        }

        let option = SettingsInput::try_from(settings)?.apply(name.as_str(), option)?;
        let nix_value = option.check_source().map_err(StageError::Option)?;
        let key = check_key(&option);

        log::debug!(
            "staging option {name} ({}, priority {}, host {:?})",
            option.mode,
            option.effective_priority(),
            option.host
        );
        self.options.insert(name.clone(), OptionChange::Set(option));
        self.normalize(managed);

        Ok(self.staged_option(name).map(|_| CheckNeeded {
            key,
            nix_value: Some(nix_value),
        }))
    }

    pub fn stage_reset(&mut self, name: OptionName, managed: &ManagedState) {
        if managed.options.contains_key(&name) {
            self.options.insert(name, OptionChange::Reset);
        } else {
            self.options.remove(&name);
        }
    }

    pub fn stage_package(
        &mut self,
        attr: &str,
        change: PackageChange,
        managed: &ManagedState,
    ) -> Result<(), StageError> {
        drakeflake_validate::parse_package(attr).map_err(StageError::Package)?;

        let attr = PackageAttr::from(attr.strip_prefix("pkgs.").unwrap_or(attr));
        self.packages.insert(attr, change);
        self.normalize(managed);
        Ok(())
    }

    /// A source that is in use already keeps its revision.
    pub fn stage_pinned(
        &mut self,
        attr: &str,
        package: PinnedPackage,
        pin: Pin,
        managed: &ManagedState,
    ) -> Result<(), StageError> {
        let origin = package.from.clone();
        self.stage_package(attr, PackageChange::Take(package), managed)?;
        self.add_source(origin, pin, managed);
        Ok(())
    }

    pub fn stage_module(&mut self, path: ModulePath, pin: Pin, managed: &ManagedState) {
        self.modules.insert(path, ModuleChange::Add);
        self.add_source(Origin::Hardware, pin, managed);
        self.normalize(managed);
    }

    pub fn stage_module_removal(&mut self, path: ModulePath, managed: &ManagedState) {
        self.modules.insert(path, ModuleChange::Remove);
        self.normalize(managed);
    }

    pub fn stage_update(&mut self, origin: Origin, pin: Pin, managed: &ManagedState) {
        self.sources.insert(origin, pin);
        self.normalize(managed);
    }

    fn add_source(&mut self, origin: Origin, pin: Pin, managed: &ManagedState) {
        if !self.plan(managed).sources.contains_key(&origin) {
            self.sources.insert(origin, pin);
        }
    }

    pub fn unstage(&mut self, key: &ChangeKey) {
        match key {
            ChangeKey::Option(name) => {
                self.options.remove(name);
            }
            ChangeKey::Package(attr) => {
                self.packages.remove(attr);
            }
            ChangeKey::Module(path) => {
                self.modules.remove(path);
            }
            ChangeKey::Source(origin) => {
                self.sources.remove(origin);
            }
        }
    }

    pub fn clear(&mut self) {
        self.options.clear();
        self.packages.clear();
        self.modules.clear();
        self.sources.clear();
    }

    #[must_use = "only builds the planned state"]
    pub fn plan(&self, managed: &ManagedState) -> ManagedState {
        let mut plan = managed.clone();

        for (name, staged) in &self.options {
            match staged {
                OptionChange::Set(option) => {
                    plan.options.insert(name.clone(), option.clone());
                }
                OptionChange::Reset => {
                    plan.options.remove(name);
                }
            }
        }

        for (attr, staged) in &self.packages {
            match staged {
                PackageChange::Add => {
                    plan.pinned.remove(attr);
                    plan.packages.insert(attr.clone());
                }
                PackageChange::Remove => {
                    plan.pinned.remove(attr);
                    plan.packages.remove(attr);
                }
                PackageChange::Take(package) => {
                    plan.packages.remove(attr);
                    plan.pinned.insert(attr.clone(), package.clone());
                }
            }
        }

        for (path, staged) in &self.modules {
            match staged {
                ModuleChange::Add => plan.modules.insert(path.clone()),
                ModuleChange::Remove => plan.modules.remove(path),
            };
        }

        let mut sources = core::mem::take(&mut plan.sources);
        sources.extend(self.sources.clone());
        sources.retain(|origin, _| plan.uses(origin));
        plan.sources = sources;

        plan
    }

    pub fn normalize(&mut self, managed: &ManagedState) {
        self.options.retain(|name, staged| match staged {
            OptionChange::Set(option) => managed.options.get(name) != Some(option),
            OptionChange::Reset => managed.options.contains_key(name),
        });

        self.packages.retain(|attr, staged| match staged {
            PackageChange::Add => !managed.packages.contains(attr),
            PackageChange::Remove => {
                managed.packages.contains(attr) || managed.pinned.contains_key(attr)
            }
            PackageChange::Take(package) => managed.pinned.get(attr) != Some(package),
        });

        self.modules.retain(|path, staged| match staged {
            ModuleChange::Add => !managed.modules.contains(path),
            ModuleChange::Remove => managed.modules.contains(path),
        });

        let planned = self.plan(managed).sources;
        self.sources.retain(|origin, pin| {
            planned.contains_key(origin) && managed.sources.get(origin) != Some(pin)
        });
    }

    pub fn merge(
        &mut self,
        restored: Self,
        managed: &ManagedState,
    ) -> Vec<(OptionName, CheckNeeded)> {
        let mut checks = Vec::new();

        for (name, staged) in restored.options {
            let Entry::Vacant(slot) = self.options.entry(name.clone()) else {
                continue;
            };

            if let OptionChange::Set(option) = &staged {
                let nix_value = option
                    .check_source()
                    .inspect_err(|error| {
                        log::warn!("restored value of {name} cannot be rendered: {error}");
                    })
                    .ok();

                checks.push((
                    name,
                    CheckNeeded {
                        key: check_key(option),
                        nix_value,
                    },
                ));
            }

            slot.insert(staged);
        }

        for (attr, staged) in restored.packages {
            self.packages.entry(attr).or_insert(staged);
        }

        for (path, staged) in restored.modules {
            self.modules.entry(path).or_insert(staged);
        }

        for (origin, pin) in restored.sources {
            self.sources.entry(origin).or_insert(pin);
        }

        // Restored values may equal what the file holds now after an external edit or a reload.
        self.normalize(managed);

        checks
    }

    #[must_use = "only reads the state"]
    pub fn option_state(&self, name: &OptionName, managed: &ManagedState) -> OptionState {
        match self.options.get(name) {
            Some(OptionChange::Set(_)) => OptionState::Set,
            Some(OptionChange::Reset) => OptionState::Reset,
            None if managed.options.contains_key(name) => OptionState::Managed,
            None => OptionState::Untouched,
        }
    }

    #[must_use = "only reads the state"]
    pub fn package_state(&self, attr: &PackageAttr, managed: &ManagedState) -> PackageState {
        match self.packages.get(attr) {
            Some(PackageChange::Add | PackageChange::Take(_)) => PackageState::Add,
            Some(PackageChange::Remove) => PackageState::Remove,
            None if managed.packages.contains(attr) || managed.pinned.contains_key(attr) => {
                PackageState::Managed
            }
            None => PackageState::Untouched,
        }
    }
}

/// Priority and host scope do not change the value, so they stay out of the key.
#[must_use = "only builds the key"]
pub fn check_key(option: &ManagedOption) -> String {
    format!("{}:{}", option.mode, option.input)
}
