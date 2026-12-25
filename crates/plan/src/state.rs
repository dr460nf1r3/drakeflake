use core::fmt;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::PathBuf;

use drakeflake_render::{OptionName, PackageAttr, SpecialisationName, UserName};
use serde::{Deserialize, Serialize};

use crate::customise::Customisation;
use crate::flake_module::FlakeModule;
use crate::header::{FILE_NAME, state_line};
use crate::more_packages::count;
use crate::option::ManagedOption;
use crate::source::{ModulePath, Origin, Pin, PinnedPackage};

static NOTHING: ManagedState = ManagedState {
    options: BTreeMap::new(),
    packages: BTreeSet::new(),
    pinned: BTreeMap::new(),
    modules: BTreeSet::new(),
    sources: BTreeMap::new(),
    specialisations: BTreeMap::new(),
    home_packages: BTreeMap::new(),
    user_packages: BTreeMap::new(),
    allowed_unfree: BTreeSet::new(),
    permitted_insecure: BTreeSet::new(),
    customised: BTreeMap::new(),
    flake_modules: BTreeSet::new(),
};

/// A field of a newer version is refused, because the next save would drop it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManagedState {
    #[serde(default)]
    pub options: BTreeMap<OptionName, ManagedOption>,
    #[serde(default)]
    pub packages: BTreeSet<PackageAttr>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pinned: BTreeMap<PackageAttr, PinnedPackage>,
    /// Modules of nixos-hardware.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub modules: BTreeSet<ModulePath>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sources: BTreeMap<Origin, Pin>,
    /// NixOS ignores a specialisation inside another one, so these states have none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub specialisations: BTreeMap<SpecialisationName, Self>,
    /// Installed through Home Manager.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub home_packages: BTreeMap<UserName, BTreeSet<PackageAttr>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub user_packages: BTreeMap<UserName, BTreeSet<PackageAttr>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub allowed_unfree: BTreeSet<String>,
    /// Name and version, as `permittedInsecurePackages` wants them.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub permitted_insecure: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub customised: BTreeMap<PackageAttr, Customisation>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub flake_modules: BTreeSet<FlakeModule>,
}

#[derive(Debug)]
pub enum StateError {
    Corrupt(serde_json::Error),
    Read { path: PathBuf, source: io::Error },
    NotGenerated(PathBuf),
}

impl ManagedState {
    #[must_use = "only checks the state"]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[must_use = "only counts the entries"]
    pub fn len(&self) -> usize {
        self.option_count()
            + self.package_count()
            + self.modules.len()
            + self.flake_modules.len()
            + self.allowance_count()
    }

    #[must_use = "only compares the origins"]
    pub fn uses(&self, origin: &Origin) -> bool {
        match origin {
            Origin::Hardware => !self.modules.is_empty(),
            Origin::Pull(_) | Origin::Channel(_) | Origin::Revision(_) => {
                self.pinned.values().any(|package| package.from == *origin)
            }
        }
    }

    /// `None` is the configuration itself.
    #[must_use = "only reads the state"]
    pub fn of(&self, specialisation: Option<&SpecialisationName>) -> &Self {
        specialisation.map_or(self, |name| {
            self.specialisations.get(name).unwrap_or(&NOTHING)
        })
    }

    #[must_use = "only counts"]
    pub fn option_count(&self) -> usize {
        let inner: usize = self.specialisations.values().map(Self::option_count).sum();
        self.options.len() + inner
    }

    #[must_use = "only counts"]
    pub fn package_count(&self) -> usize {
        let inner: usize = self.specialisations.values().map(Self::package_count).sum();
        self.packages.len()
            + self.pinned.len()
            + self.customised.len()
            + count(&self.home_packages)
            + count(&self.user_packages)
            + inner
    }

    #[must_use = "the parsed state is the only result"]
    pub fn parse(text: &str) -> Result<Option<Self>, StateError> {
        state_line(text).map_or(Ok(None), |line| {
            serde_json::from_str(line)
                .map(Some)
                .map_err(StateError::Corrupt)
        })
    }
}

impl fmt::Display for StateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Corrupt(err) => write!(
                f,
                "corrupt state line in {FILE_NAME}, or one of a newer version: {err}"
            ),
            Self::Read { path, source } => {
                write!(f, "cannot read {}: {source}", path.display())
            }
            Self::NotGenerated(path) => write!(
                f,
                "{} exists but was not generated by DrakeFlake, so it is never overwritten",
                path.display()
            ),
        }
    }
}

impl core::error::Error for StateError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Corrupt(err) => Some(err),
            Self::Read { path: _, source } => Some(source),
            Self::NotGenerated(_) => None,
        }
    }
}

pub fn check_state_line(text: &str) -> Result<(), StateError> {
    ManagedState::parse(text).map(drop)
}
