//! The generations of a Home Manager that runs on its own. They belong to the user.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_closure::{generations_of, number};
use drakeflake_flake::SystemKind;

use super::{
    CURRENT_SYSTEM, Generation, GenerationAction, PROFILES, canonical, list_generations,
    system_version,
};
use crate::hub::operations::{Exclusive, Outcome, Reporting};
use crate::hub::system::System;
use crate::hub::{Hub, HubError, Mode, find_program};

const NO_PROFILE: &str = "Home Manager has not set up this home yet.";

impl Exclusive {
    fn compare_home(&self, profile: &Path, generation: &Generation) -> Outcome {
        self.console().log(format!(
            "Changes from the current home to generation {}:",
            generation.id
        ));
        self.diff_systems(profile, &generation.path)
    }

    fn delete_home(&self, profile: &Path, id: u32) -> Outcome {
        let Some(env) = find_program("nix-env") else {
            self.console().error("nix-env is not installed.");
            return Outcome::Failed;
        };

        self.delete_from(profile, &[], &env, id)
    }
}

pub(super) fn profile() -> Option<PathBuf> {
    let user = std::env::var("USER").ok();
    drakeflake_closure::home_profile(&drakeflake_fs::home_dir()?, user.as_deref())
}

pub(super) fn list(profile: &Path) -> Vec<Generation> {
    let current = std::fs::read_link(profile).ok();
    let current = current.as_deref().and_then(Path::file_name);

    let mut found: Vec<Generation> = generations_of(profile)
        .into_iter()
        .filter_map(|link| {
            let is_current = link.path.file_name() == current;

            Some(Generation {
                id: number(&link)?,
                date: link.modified,
                path: link.path.canonicalize().ok()?,
                version: system_version(&link.path),
                kernel: None,
                specialisations: Vec::new(),
                current: is_current,
                running: is_current,
                running_specialisation: None,
                booted: false,
            })
        })
        .collect();

    found.sort_by_key(|generation| core::cmp::Reverse(generation.id));
    found
}

#[must_use = "only reads the profiles, nothing is activated"]
pub fn list_for(kind: SystemKind) -> Vec<Generation> {
    match kind {
        SystemKind::NixOs | SystemKind::Darwin => list_generations(Path::new(PROFILES)),
        SystemKind::Home => profile().map_or_else(Vec::new, |profile| list(&profile)),
    }
}

/// The store path of what runs now.
pub fn running(kind: SystemKind) -> Option<PathBuf> {
    match kind {
        SystemKind::NixOs | SystemKind::Darwin => canonical(Path::new(CURRENT_SYSTEM)),
        SystemKind::Home => profile().as_deref().and_then(canonical),
    }
}

pub(super) fn act(hub: &Arc<Hub>, id: u32, action: &GenerationAction) -> Result<(), HubError> {
    let profile = profile().ok_or_else(|| HubError::invalid(NO_PROFILE))?;

    let generation = list(&profile)
        .into_iter()
        .find(|generation| generation.id == id)
        .ok_or_else(|| HubError::invalid(format!("Generation {id} does not exist")))?;

    log::info!("generation {id} of the home: {action:?}");

    match action {
        GenerationAction::Compare => {
            hub.spawn_exclusive("generation", Reporting::Shown, move |run| {
                run.compare_home(&profile, &generation)
            })
        }
        GenerationAction::Switch => {
            hub.spawn_exclusive("generation", Reporting::Shown, move |run| {
                System::Home.activate_generation(run, &generation, Mode::Switch)
            })
        }
        GenerationAction::Delete if generation.current => Err(HubError::invalid(format!(
            "Generation {id} is in use, so it stays."
        ))),
        GenerationAction::Delete => {
            hub.spawn_exclusive("generation", Reporting::Shown, move |run| {
                run.delete_home(&profile, id)
            })
        }
        GenerationAction::Test | GenerationAction::Boot | GenerationAction::Specialisation(_) => {
            Err(HubError::invalid(
                "A generation of a home can only be switched to.",
            ))
        }
    }
}

#[cfg(test)]
mod tests;
