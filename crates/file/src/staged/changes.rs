use std::collections::BTreeMap;

use drakeflake_render::{OptionName, PackageAttr, SpecialisationName, UserName};
use drakeflake_state::{
    FlakeModule, ManagedOption, ManagedState, ModulePath, Origin, Pin, PinnedPackage,
};
use serde::Serialize;
use serde_json::Value;

use super::change::{
    ChangeKey, CustomChange, EntryChange, OptionChange, OptionState, PackageChange, PackageState,
};
use super::customised::installs;
use super::settings::{SettingsInput, StageError};
use crate::ManagedOptionExt as _;

static NOTHING: StagedChanges = StagedChanges {
    options: BTreeMap::new(),
    packages: BTreeMap::new(),
    modules: BTreeMap::new(),
    sources: BTreeMap::new(),
    specialisations: BTreeMap::new(),
    home_packages: BTreeMap::new(),
    user_packages: BTreeMap::new(),
    allowed_unfree: BTreeMap::new(),
    permitted_insecure: BTreeMap::new(),
    customised: BTreeMap::new(),
    flake_modules: BTreeMap::new(),
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckNeeded {
    pub key: String,
    /// `None` when the stored value cannot be rendered, so the check has nothing to evaluate.
    pub nix_value: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct StagedChanges {
    pub(super) options: BTreeMap<OptionName, OptionChange>,
    pub(super) packages: BTreeMap<PackageAttr, PackageChange>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) modules: BTreeMap<ModulePath, EntryChange>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) sources: BTreeMap<Origin, Pin>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) specialisations: BTreeMap<SpecialisationName, Self>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) home_packages: BTreeMap<UserName, BTreeMap<PackageAttr, EntryChange>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) user_packages: BTreeMap<UserName, BTreeMap<PackageAttr, EntryChange>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) allowed_unfree: BTreeMap<String, EntryChange>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) permitted_insecure: BTreeMap<String, EntryChange>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) customised: BTreeMap<PackageAttr, CustomChange>,
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "super::flake_modules::by_text"
    )]
    pub(super) flake_modules: BTreeMap<FlakeModule, EntryChange>,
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
    pub const fn modules(&self) -> &BTreeMap<ModulePath, EntryChange> {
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
            && self.home_packages.is_empty()
            && self.user_packages.is_empty()
            && self.allowed_unfree.is_empty()
            && self.permitted_insecure.is_empty()
            && self.customised.is_empty()
            && self.flake_modules.is_empty()
            && self.specialisations.values().all(Self::is_empty)
    }

    #[must_use = "only counts"]
    pub fn len(&self) -> usize {
        let inner: usize = self.specialisations.values().map(Self::len).sum();
        self.options.len()
            + self.packages.len()
            + self.modules.len()
            + self.customised.len()
            + self.count_more()
            + self.flake_modules.len()
            + inner
    }

    #[must_use = "only reads the state"]
    pub const fn specialisations(&self) -> &BTreeMap<SpecialisationName, Self> {
        &self.specialisations
    }

    /// `None` is the configuration itself.
    #[must_use = "only reads the state"]
    pub fn of(&self, specialisation: Option<&SpecialisationName>) -> &Self {
        specialisation.map_or(self, |name| {
            self.specialisations.get(name).unwrap_or(&NOTHING)
        })
    }

    pub fn of_mut(&mut self, specialisation: Option<&SpecialisationName>) -> &mut Self {
        match specialisation {
            Some(name) => self.specialisations.entry(name.clone()).or_default(),
            None => self,
        }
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
        self.drop_customised(&attr);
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
        self.modules.insert(path, EntryChange::Add);
        self.add_source(Origin::Hardware, pin, managed);
        self.normalize(managed);
    }

    pub fn stage_module_removal(&mut self, path: ModulePath, managed: &ManagedState) {
        self.modules.insert(path, EntryChange::Remove);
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
                self.drop_customised(attr);
            }
            ChangeKey::Module(path) => {
                self.modules.remove(path);
            }
            ChangeKey::Source(origin) => {
                self.sources.remove(origin);
            }
            ChangeKey::HomePackage(user, attr) => {
                if let Some(packages) = self.home_packages.get_mut(user) {
                    packages.remove(attr);
                }
            }
            ChangeKey::UserPackage(user, attr) => {
                if let Some(packages) = self.user_packages.get_mut(user) {
                    packages.remove(attr);
                }
            }
            ChangeKey::Allow(name) => {
                self.allowed_unfree.remove(name);
                self.permitted_insecure.remove(name);
            }
            ChangeKey::Custom(attr) => {
                self.customised.remove(attr);
            }
            ChangeKey::FlakeModule(module) => {
                self.flake_modules.remove(module);
            }
            ChangeKey::In(name, inner) => {
                if let Some(changes) = self.specialisations.get_mut(name) {
                    changes.unstage(inner);
                }
            }
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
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
            None if managed.packages.contains(attr)
                || managed.pinned.contains_key(attr)
                || installs(managed, attr) =>
            {
                PackageState::Managed
            }
            None if self.adds_customised(attr) => PackageState::Add,
            None => PackageState::Untouched,
        }
    }
}

/// Priority and host scope do not change the value, so they stay out of the key.
#[must_use = "only builds the key"]
pub fn check_key(option: &ManagedOption) -> String {
    format!("{}:{}", option.mode, option.input)
}
