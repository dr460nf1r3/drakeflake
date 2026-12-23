//! The saved flakes. The list is never empty, and one of them is loaded at a time.

mod name;

use core::fmt;

use serde::{Deserialize, Serialize};

pub use self::name::{BadTargetName, TargetName};
use crate::Nix;
use crate::switches::Enabled;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SavedTarget {
    pub name: TargetName,
    #[serde(flatten)]
    pub nix: Nix,
    /// Whether the tray checks this flake.
    pub tray: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "StoredTargets")]
pub struct Targets {
    active: TargetName,
    #[serde(rename = "targets")]
    list: Vec<SavedTarget>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetsError {
    Name(BadTargetName),
    Taken(TargetName),
    Unknown(String),
    Active,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

/// `nix` is the single target of older files.
#[derive(Deserialize)]
struct StoredTargets {
    #[serde(default)]
    active: Option<String>,
    #[serde(default)]
    targets: Vec<StoredTarget>,
    #[serde(default)]
    nix: Option<Nix>,
}

#[derive(Deserialize)]
struct StoredTarget {
    name: TargetName,
    #[serde(flatten)]
    nix: Nix,
    tray: Option<bool>,
}

impl From<Nix> for SavedTarget {
    fn from(nix: Nix) -> Self {
        Self {
            name: TargetName::for_flake(&nix.flake_path),
            nix,
            tray: true,
        }
    }
}

impl From<Nix> for Targets {
    fn from(nix: Nix) -> Self {
        let target = SavedTarget::from(nix);

        Self {
            active: target.name.clone(),
            list: vec![target],
        }
    }
}

impl Default for Targets {
    fn default() -> Self {
        Self::from(Nix::default())
    }
}

impl TryFrom<StoredTargets> for Targets {
    type Error = TargetsError;

    fn try_from(stored: StoredTargets) -> Result<Self, Self::Error> {
        let mut list: Vec<SavedTarget> = Vec::with_capacity(stored.targets.len());

        for StoredTarget { name, nix, tray } in stored.targets {
            if list.iter().any(|known| known.name == name) {
                return Err(TargetsError::Taken(name));
            }

            let tray = tray.unwrap_or(list.is_empty());
            list.push(SavedTarget { name, nix, tray });
        }

        let Some(first) = list.first() else {
            return Ok(Self::from(stored.nix.unwrap_or_default()));
        };

        let active = list
            .iter()
            .find(|target| Some(target.name.as_str()) == stored.active.as_deref())
            .unwrap_or(first)
            .name
            .clone();

        Ok(Self { active, list })
    }
}

impl Targets {
    #[must_use = "only reads the target"]
    #[expect(
        clippy::expect_used,
        clippy::missing_panics_doc,
        reason = "every constructor and edit keeps a target"
    )]
    pub fn active(&self) -> &SavedTarget {
        self.find(self.active.as_str())
            .or_else(|| self.list.first())
            .expect("the list is never empty")
    }

    pub fn iter(&self) -> impl Iterator<Item = &SavedTarget> {
        self.list.iter()
    }

    #[must_use = "only reads the target"]
    pub fn find(&self, name: &str) -> Option<&SavedTarget> {
        self.list.iter().find(|target| target.name.as_str() == name)
    }

    #[must_use = "only compares the names"]
    pub fn is_active(&self, target: &SavedTarget) -> bool {
        target.name == self.active
    }

    /// The targets the tray checks, each with its name when there are several to tell apart.
    pub fn for_tray(&self) -> impl Iterator<Item = (Option<&TargetName>, &SavedTarget)> {
        let several = self.list.len() > 1;

        self.list
            .iter()
            .filter(|target| target.tray)
            .map(move |target| (several.then_some(&target.name), target))
    }

    /// A free name for a new target of `flake`.
    #[must_use = "only suggests a name"]
    pub fn free_name(&self, flake: &str) -> TargetName {
        let base = TargetName::for_flake(flake);

        core::iter::once(base.clone())
            .chain((2..=self.list.len() + 1).map(|number| base.numbered(number)))
            .find(|name| self.find(name.as_str()).is_none())
            .unwrap_or(base)
    }

    pub fn select(&mut self, name: &str) -> Result<(), TargetsError> {
        self.active = self.get(name)?.name.clone();
        Ok(())
    }

    /// A lone target that still has the name of its flake is renamed with it, so the first setup
    /// does not leave the name of the default folder.
    pub fn set_active_nix(&mut self, nix: Nix) {
        let alone = self.list.len() == 1;
        let active = self.active.clone();
        let Some(target) = self.list.iter_mut().find(|target| target.name == active) else {
            return;
        };

        if alone && target.name == TargetName::for_flake(&target.nix.flake_path) {
            target.name = TargetName::for_flake(&nix.flake_path);
            self.active = target.name.clone();
        }

        target.nix = nix;
    }

    pub fn add(&mut self, name: &str, nix: Nix) -> Result<(), TargetsError> {
        let name = self.checked_name(name, None)?;

        self.list.push(SavedTarget {
            name,
            nix,
            tray: false,
        });

        Ok(())
    }

    pub fn edit(&mut self, old: &str, name: &str, nix: Nix) -> Result<(), TargetsError> {
        let name = self.checked_name(name, Some(old))?;
        let target = self.get_mut(old)?;

        target.name = name.clone();
        target.nix = nix;

        if self.active.as_str() == old {
            self.active = name;
        }

        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<SavedTarget, TargetsError> {
        if self.active.as_str() == name {
            return Err(TargetsError::Active);
        }

        self.list
            .extract_if(.., |target| target.name.as_str() == name)
            .next()
            .ok_or_else(|| TargetsError::Unknown(name.to_owned()))
    }

    pub fn move_one(&mut self, name: &str, direction: Direction) {
        let at = self
            .list
            .iter()
            .position(|target| target.name.as_str() == name);

        let upper = match direction {
            Direction::Up => at.and_then(|at| at.checked_sub(1)),
            Direction::Down => at,
        };

        if let Some(pair) = upper.and_then(|upper| self.list.get_mut(upper..=upper + 1)) {
            pair.reverse();
        }
    }

    pub fn set_tray(&mut self, name: &str, enabled: Enabled) -> Result<(), TargetsError> {
        self.get_mut(name)?.tray = enabled == Enabled::On;
        Ok(())
    }

    fn get(&self, name: &str) -> Result<&SavedTarget, TargetsError> {
        self.find(name)
            .ok_or_else(|| TargetsError::Unknown(name.to_owned()))
    }

    fn get_mut(&mut self, name: &str) -> Result<&mut SavedTarget, TargetsError> {
        self.list
            .iter_mut()
            .find(|target| target.name.as_str() == name)
            .ok_or_else(|| TargetsError::Unknown(name.to_owned()))
    }

    fn checked_name(&self, name: &str, current: Option<&str>) -> Result<TargetName, TargetsError> {
        let name: TargetName = name.parse().map_err(TargetsError::Name)?;

        if current != Some(name.as_str()) && self.find(name.as_str()).is_some() {
            return Err(TargetsError::Taken(name));
        }

        Ok(name)
    }
}

impl fmt::Display for TargetsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(error) => error.fmt(f),
            Self::Taken(name) => write!(f, "There are two targets named \"{name}\"."),
            Self::Unknown(name) => write!(f, "There is no target named \"{name}\"."),
            Self::Active => f.write_str("The loaded target cannot be removed."),
        }
    }
}

impl core::error::Error for TargetsError {}

#[cfg(test)]
mod tests;
