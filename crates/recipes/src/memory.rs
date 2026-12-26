//! Which recipe set what, in one file per target in the state folder of the app.

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use drakeflake_render::{OptionName, PackageAttr, UserName};
use drakeflake_state::InputMode;
use serde::{Deserialize, Serialize};

use crate::recipe::Choices;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Used {
    /// Only what the recipe asked for, also in a list that holds more.
    pub input: String,
    #[serde(default, skip_serializing_if = "InputMode::is_typed")]
    pub mode: InputMode,
    /// The recipe put it there. Otherwise it was there before.
    pub staged: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsedPackage {
    pub attr: PackageAttr,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home: Option<UserName>,
    pub staged: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    #[serde(default)]
    pub choices: Choices,
    #[serde(default)]
    pub ticked: BTreeSet<String>,
    #[serde(default)]
    pub settings: BTreeMap<OptionName, Used>,
    #[serde(default)]
    pub packages: Vec<UsedPackage>,
}

/// By the id of the recipe.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Memory(BTreeMap<String, Record>);

impl UsedPackage {
    #[must_use = "only compares the package"]
    pub fn is(&self, attr: &PackageAttr, home: Option<&UserName>) -> bool {
        self.attr == *attr && self.home.as_ref() == home
    }
}

impl Record {
    /// Whether "Remove" has something to look for.
    #[must_use = "only looks at the record"]
    pub fn has_staged(&self) -> bool {
        self.settings.values().any(|used| used.staged)
            || self.packages.iter().any(|used| used.staged)
    }
}

impl Memory {
    /// `None` when no state folder is usable, so nothing is kept.
    #[must_use = "only computes the path"]
    pub fn file(target: &str) -> Option<PathBuf> {
        let dir = drakeflake_fs::state_dir()
            .inspect_err(|error| log::warn!("recipes are not remembered: {error}"))
            .ok()?;

        let name = drakeflake_fs::fnv1a_hex(target.as_bytes());
        Some(dir.join("recipes").join(format!("{name}.json")))
    }

    #[must_use = "the records are only read"]
    pub fn read(file: &Path) -> Self {
        let read = std::fs::read_to_string(file)
            .and_then(|text| serde_json::from_str(&text).map_err(io::Error::from));

        read.unwrap_or_else(|error| {
            if error.kind() != io::ErrorKind::NotFound {
                log::warn!("cannot read the recipes in {}: {error}", file.display());
            }

            Self::default()
        })
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }

        drakeflake_fs::atomic_write(file, &serde_json::to_string(self)?)
    }

    #[must_use = "only looks the record up"]
    pub fn get(&self, recipe: &str) -> Option<&Record> {
        self.0.get(recipe)
    }

    pub fn others(&self, recipe: &str) -> impl Iterator<Item = &Record> {
        self.0
            .iter()
            .filter(move |(id, _)| *id != recipe)
            .map(|(_, record)| record)
    }

    /// Ticks a step or takes the tick back. `untouched` is the record of a recipe that staged nothing.
    pub fn tick(&mut self, recipe: &str, step: &str, untouched: Record) {
        let record = self.0.entry(recipe.to_owned()).or_insert(untouched);

        if !record.ticked.remove(step) {
            record.ticked.insert(step.to_owned());
        }
    }

    /// `None` forgets the recipe. What another recipe also uses stays in the file, and from now on
    /// that one removes it.
    pub fn put(&mut self, recipe: &str, record: Option<Record>) {
        let now = record.clone().unwrap_or_default();

        let old = match record {
            Some(record) => self.0.insert(recipe.to_owned(), record),
            None => self.0.remove(recipe),
        }
        .unwrap_or_default();

        for (name, used) in old.settings.iter().filter(|(_, used)| used.staged) {
            if now.settings.contains_key(name) {
                continue;
            }

            if let Some(heir) = self.others_mut(recipe).find_map(|other| {
                other
                    .settings
                    .get_mut(name)
                    .filter(|heir| heir.input == used.input)
            }) {
                heir.staged = true;
            }
        }

        for used in old.packages.iter().filter(|used| used.staged) {
            let same = |other: &UsedPackage| other.is(&used.attr, used.home.as_ref());

            if now.packages.iter().any(same) {
                continue;
            }

            if let Some(heir) = self
                .others_mut(recipe)
                .find_map(|other| other.packages.iter_mut().find(|heir| same(heir)))
            {
                heir.staged = true;
            }
        }
    }

    fn others_mut(&mut self, recipe: &str) -> impl Iterator<Item = &mut Record> {
        self.0
            .iter_mut()
            .filter(move |(id, _)| *id != recipe)
            .map(|(_, record)| record)
    }
}
