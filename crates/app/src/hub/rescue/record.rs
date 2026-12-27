//! Which commits of the app the default system came from. Nothing else links a generation to a commit.

use std::path::{Path, PathBuf};

use drakeflake_closure::system_profile;
use drakeflake_flake::{SystemKind, Target};
use drakeflake_git::Repository;
use serde::{Deserialize, Serialize};

use super::root;
use crate::hub::operations::Exclusive;
use crate::hub::{CacheRoot, Mode, state_file};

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

/// The saves of every target, the oldest first.
#[derive(Debug)]
pub struct SaveFile(PathBuf);

impl SaveFile {
    pub fn for_hub(caches: &CacheRoot) -> Option<Self> {
        state_file::locate(caches, FILE).map(Self)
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
        state_file::read(&self.0)
    }

    fn update(&self, edit: impl FnOnce(&mut Vec<Save>)) {
        state_file::update(&self.0, edit);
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
