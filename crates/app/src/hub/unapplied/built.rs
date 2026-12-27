//! The system that the saved settings were last built into, compared with what runs and what starts.

use std::path::{Path, PathBuf};

use drakeflake_closure::{generations_of, number, selected_in, system_profile};
use drakeflake_flake::SystemKind;
use serde::{Deserialize, Serialize};

use super::{Attempt, running};
use crate::hub::{Mode, generations, rescue};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Built {
    system: PathBuf,
    /// The newest generation back then. A later one came from outside of the app.
    newest: u32,
}

impl Built {
    /// `None` when the settings run and stay, or when something else was built since.
    pub fn state(&self, machine: &Machine) -> Option<Attempt> {
        let runs = machine.running.as_ref() == Some(&self.system);
        let starts = machine.default.as_ref() == Some(&self.system);
        let unchanged = machine.newest() <= self.newest;

        match (runs, starts) {
            (false, true) => Some(Attempt::NextBoot),
            (true, false) => Some(Attempt::UntilReboot),
            (false, false) if unchanged && machine.is_generation(machine.running.as_ref()) => {
                Some(if machine.is_generation(Some(&self.system)) {
                    Attempt::OlderRuns
                } else {
                    Attempt::Gone
                })
            }
            (true, true) | (false, false) => None,
        }
    }
}

pub(super) struct Machine {
    /// The generation that a running specialisation belongs to.
    running: Option<PathBuf>,
    default: Option<PathBuf>,
    generations: Vec<(u32, PathBuf)>,
}

impl Machine {
    pub fn read(kind: SystemKind) -> Self {
        let profile = match kind {
            SystemKind::Home => generations::home_profile(),
            SystemKind::NixOs | SystemKind::Darwin => Some(system_profile(&rescue::root())),
        };

        profile.map_or_else(
            || Self {
                running: running(kind),
                default: None,
                generations: Vec::new(),
            },
            |profile| Self::of(&profile, running(kind)),
        )
    }

    fn of(profile: &Path, running: Option<PathBuf>) -> Self {
        let generations: Vec<(u32, PathBuf)> = generations_of(profile)
            .iter()
            .filter_map(|link| Some((number(link)?, link.path.canonicalize().ok()?)))
            .collect();

        let running = running.map(|system| {
            generations
                .iter()
                .find(|(_, generation)| generations::has_specialisation(generation, &system))
                .map_or(system, |(_, generation)| generation.clone())
        });

        let selected = selected_in(profile);
        let default = generations
            .iter()
            .find(|(id, _)| Some(*id) == selected)
            .map(|(_, system)| system.clone());

        Self {
            running,
            default,
            generations,
        }
    }

    pub fn built(&self, mode: Mode) -> Option<Built> {
        let system = match mode {
            Mode::Boot => self.default.clone(),
            Mode::Save | Mode::Build | Mode::Vm | Mode::Test | Mode::Guard | Mode::Switch => {
                self.running.clone()
            }
        };

        Some(Built {
            system: system?,
            newest: self.newest(),
        })
    }

    fn newest(&self) -> u32 {
        self.generations
            .iter()
            .map(|(id, _)| *id)
            .max()
            .unwrap_or_default()
    }

    fn is_generation(&self, asked: Option<&PathBuf>) -> bool {
        self.generations
            .iter()
            .any(|(_, system)| Some(system) == asked)
    }
}

#[cfg(test)]
mod tests;
