//! Which commits of the app the default system came from. Nothing else links a generation to a commit.

use std::io;
use std::path::{Path, PathBuf};

use drakeflake_closure::system_profile;
use drakeflake_flake::{SystemKind, Target};
use drakeflake_git::Repository;
use serde::{Deserialize, Serialize};

use super::root;
use crate::hub::operations::Exclusive;
use crate::hub::{CacheRoot, Mode};

const FILE: &str = "saves.json";
/// Far more than a system profile has generations.
const KEPT: usize = 500;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    pub flake: PathBuf,
    pub host: String,
    pub commit: String,
    /// The default system that was made from it. "Save Only" commits before there is one.
    pub system: Option<PathBuf>,
    /// The commit that this one takes back.
    pub undoes: Option<String>,
}

/// The saves of every target, the oldest first. A test hub keeps them in its temporary folder.
#[derive(Debug)]
pub struct SaveFile(PathBuf);

impl SaveFile {
    #[cfg(not(test))]
    pub fn for_hub(_caches: &CacheRoot) -> Option<Self> {
        drakeflake_fs::state_dir()
            .inspect_err(|error| log::warn!("no state dir for the saves: {error}"))
            .ok()
            .map(|dir| Self(dir.join(FILE)))
    }

    #[cfg(test)]
    pub fn for_hub(caches: &CacheRoot) -> Option<Self> {
        Some(Self(caches.path()?.join(FILE)))
    }

    pub fn of(&self, dir: &Path, host: &str) -> Vec<Save> {
        let mut saves = self.read();
        saves.retain(|save| save.flake == dir && save.host == host);
        saves
    }

    pub fn add(&self, new: impl IntoIterator<Item = Save>) {
        self.update(|saves| {
            saves.extend(new);
            saves.drain(..saves.len().saturating_sub(KEPT));
        });
    }

    /// The new default system holds every save that was in none so far.
    fn activated(&self, dir: &Path, host: &str, system: &Path) {
        self.update(|saves| {
            for save in saves {
                if save.flake == dir && save.host == host && save.system.is_none() {
                    save.system = Some(system.to_path_buf());
                }
            }
        });
    }

    fn read(&self) -> Vec<Save> {
        let text = match std::fs::read_to_string(&self.0) {
            Ok(text) => text,
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    log::warn!("the saves in {} are not read: {error}", self.0.display());
                }

                return Vec::new();
            }
        };

        serde_json::from_str(&text)
            .inspect_err(|error| log::warn!("the saves in {} are lost: {error}", self.0.display()))
            .unwrap_or_default()
    }

    fn update(&self, edit: impl FnOnce(&mut Vec<Save>)) {
        let mut saves = self.read();
        edit(&mut saves);

        let written = serde_json::to_string(&saves)
            .map_err(io::Error::from)
            .and_then(|text| drakeflake_fs::atomic_write(&self.0, &text));

        if let Err(error) = written {
            log::warn!("cannot remember the save: {error}");
        }
    }
}

/// The saves that made `systems` and are still in effect, the newest first.
pub fn in_effect<'a>(saves: &'a [Save], systems: &[PathBuf]) -> Vec<&'a Save> {
    let holds = |save: &&Save| {
        save.system
            .as_ref()
            .is_some_and(|system| systems.contains(system))
    };

    let held: Vec<&Save> = saves.iter().filter(holds).collect();

    // An undo and the save it took back cancel each other out.
    let cancels = |undo: &Save| {
        held.iter()
            .any(|save| undo.undoes.as_ref() == Some(&save.commit))
    };

    held.iter()
        .rev()
        .copied()
        .filter(|save| !is_undone(saves, save) && !cancels(save))
        .collect()
}

fn is_undone(saves: &[Save], save: &Save) -> bool {
    saves
        .iter()
        .any(|undo| undo.undoes.as_ref() == Some(&save.commit) && !is_undone(saves, undo))
}

/// Records the last commit in `dir` as a save of the loaded target.
pub fn committed(run: &Exclusive, dir: &Path) {
    let (Some(target), Some(file)) = (
        run.session().target(),
        SaveFile::for_hub(run.hub().caches()),
    ) else {
        return;
    };

    if let Some(commit) = Repository::at(run.nix().context(), dir).commit("HEAD") {
        file.add([Save {
            flake: dir.to_path_buf(),
            host: target.host.to_string(),
            commit,
            ..Save::default()
        }]);
    }
}

/// To be called after the commit of a rebuild that worked.
pub fn activated(run: &Exclusive, target: &Target, mode: Mode) {
    let is_default = matches!(mode, Mode::Switch | Mode::Boot | Mode::Guard);

    if !is_default || target.kind != SystemKind::NixOs {
        return;
    }

    if let Some(dir) = target.local_dir()
        && let Some(file) = SaveFile::for_hub(run.hub().caches())
        && let Ok(system) = system_profile(&root()).canonicalize()
    {
        file.activated(&dir, target.host.as_str(), &system);
    }
}

#[cfg(test)]
mod tests;
