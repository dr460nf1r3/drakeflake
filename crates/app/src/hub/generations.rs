mod home;
mod listing;

use core::str::FromStr;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_closure::{Link, SYSTEM_PROFILE, generations_of, number, selected_in};
pub(super) use home::{list_for, profile as home_profile, running};
pub use listing::Listing;
pub(super) use listing::{has_specialisation, running_version};
use serde::Serialize;

use super::argv::arg;
use super::cleanup::delete_command;
use super::listing::{list, readable};
use super::operations::{Exclusive, Operation, Outcome};
use super::programs::find_root_program;
use super::rebuild::console_elevation;
use super::system::{System, activate_specialisation};
use super::{GenerationsMsg, Hub, HubError, Mode, find_program, unapplied};

pub(super) const CURRENT_SYSTEM: &str = "/run/current-system";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Generation {
    pub id: u32,
    #[serde(serialize_with = "super::qml_path::lossy")]
    pub path: PathBuf,
    pub date: Option<u64>,
    #[serde(serialize_with = "super::qml_path::or_empty")]
    pub version: Option<String>,
    #[serde(serialize_with = "super::qml_path::or_empty")]
    pub kernel: Option<String>,
    pub specialisations: Vec<String>,
    pub current: bool,
    pub running: bool,
    pub running_specialisation: Option<String>,
    pub booted: bool,
}

impl Generation {
    const fn is_in_use(&self) -> bool {
        self.running || self.booted || self.current
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerationAction {
    Compare,
    Switch,
    Test,
    Boot,
    Delete,
    /// Until the next reboot, because `switch` would make it the default at boot.
    Specialisation(String),
}

impl GenerationAction {
    const fn operation(&self) -> Operation {
        match self {
            Self::Compare => Operation::Compare,
            Self::Delete => Operation::DeleteGeneration,
            Self::Switch | Self::Test | Self::Boot | Self::Specialisation(_) => {
                Operation::Generation
            }
        }
    }

    pub const fn mode(&self) -> Option<Mode> {
        match self {
            Self::Compare | Self::Delete => None,
            Self::Switch => Some(Mode::Switch),
            Self::Test | Self::Specialisation(_) => Some(Mode::Test),
            Self::Boot => Some(Mode::Boot),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownAction(String);

impl core::fmt::Display for UnknownAction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Unknown generation action \"{}\"", self.0)
    }
}

impl core::error::Error for UnknownAction {}

impl FromStr for GenerationAction {
    type Err = UnknownAction;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "compare" => Ok(Self::Compare),
            "switch" => Ok(Self::Switch),
            "test" => Ok(Self::Test),
            "boot" => Ok(Self::Boot),
            "delete" => Ok(Self::Delete),
            _ => text
                .strip_prefix("specialisation:")
                .map(|name| Self::Specialisation(name.to_owned()))
                .ok_or_else(|| UnknownAction(text.to_owned())),
        }
    }
}

struct Pointers {
    current: Option<u32>,
    running: Option<PathBuf>,
    booted: Option<PathBuf>,
}

impl Pointers {
    fn read(profile: &Path) -> Self {
        Self {
            current: selected_in(profile),
            running: canonical(Path::new(CURRENT_SYSTEM)),
            booted: canonical(Path::new("/run/booted-system")),
        }
    }
}

impl Exclusive {
    fn compare_generation(&self, generation: &Generation) -> Outcome {
        self.console().log(format!(
            "Changes from the running system to generation {}:",
            generation.id
        ));
        self.diff_systems(Path::new(CURRENT_SYSTEM), &generation.path)
    }

    fn delete_generation(&self, generation: &Generation) -> Outcome {
        let env = match find_root_program("nix-env") {
            Ok(env) => env,
            Err(error) => {
                self.console().error(error.to_string());
                return Outcome::Failed;
            }
        };

        let Some(elevation) = console_elevation(self.console()) else {
            self.console()
                .error("Deleting a generation needs a way to get root (pkexec, run0 or sudo).");
            return Outcome::Failed;
        };

        self.delete_from(
            Path::new(SYSTEM_PROFILE),
            &elevation.prefix(),
            &env,
            generation.id,
        )
    }

    fn delete_from(&self, profile: &Path, prefix: &[OsString], env: &Path, id: u32) -> Outcome {
        let command = delete_command(prefix, env, profile, &[id]);
        let outcome = self.in_work_dir(|dir| self.stream_command(&command, dir));

        self.mail().generations.post(GenerationsMsg::StoreChanged);
        outcome
    }

    pub(super) fn diff_systems(&self, current: &Path, target: &Path) -> Outcome {
        let (program, args): (PathBuf, Vec<OsString>) = if let Some(nvd) = find_program("nvd") {
            (nvd, vec![arg("diff"), arg(current), arg(target)])
        } else if let Some(nix) = find_program("nix") {
            (
                nix,
                vec![
                    arg("--extra-experimental-features"),
                    arg("nix-command"),
                    arg("store"),
                    arg("diff-closures"),
                    arg(current),
                    arg(target),
                ],
            )
        } else {
            self.console()
                .error("Neither nvd nor nix is available to compare systems.");
            return Outcome::Failed;
        };

        log::debug!("comparing systems with {}", program.display());
        self.in_work_dir(|dir| self.stream_pty(program.as_os_str(), &args, dir))
    }
}

pub fn act(hub: &Arc<Hub>, id: u32, action: GenerationAction) -> Result<(), HubError> {
    let can = hub.capabilities();
    if !can.generations {
        return Err(HubError::invalid(
            "This machine's generations are not this host's.",
        ));
    }

    if let Some(mode) = action.mode()
        && !can.generation_modes.contains(&mode)
    {
        return Err(HubError::invalid(format!(
            "Generations of this host cannot be activated with {}.",
            mode.verb()
        )));
    }

    let system = hub
        .target()
        .map_or_else(System::native, |target| System::from(target.kind));

    if system == System::Home {
        return home::act(hub, id, &action);
    }

    let generation = generation_by_id(Path::new(SYSTEM_PROFILE), id)
        .ok_or_else(|| HubError::invalid(format!("Generation {id} does not exist")))?;

    log::info!(
        "generation {id}: {action:?} ({})",
        generation.path.display()
    );

    if let Some(reason) = refusal(&generation, &action) {
        return Err(HubError::invalid(reason));
    }

    hub.spawn_exclusive(action.operation(), move |run| {
        let activate = |mode| activate(run, system, &generation, mode);

        match action {
            GenerationAction::Compare => run.compare_generation(&generation),
            GenerationAction::Delete => run.delete_generation(&generation),
            GenerationAction::Switch => activate(Mode::Switch),
            GenerationAction::Test => activate(Mode::Test),
            GenerationAction::Boot => activate(Mode::Boot),
            GenerationAction::Specialisation(name) => {
                let outcome = activate_specialisation(run, &generation, &name);
                unapplied::post_selected(run);
                outcome
            }
        }
    })
}

fn activate(run: &Exclusive, system: System, generation: &Generation, mode: Mode) -> Outcome {
    let outcome = system.activate_generation(run, generation, mode);
    unapplied::post_selected(run);
    outcome
}

fn refusal(generation: &Generation, action: &GenerationAction) -> Option<String> {
    match action {
        GenerationAction::Delete => generation.is_in_use().then(|| {
            format!(
                "Generation {} is running, booted or the default at boot, so it stays.",
                generation.id
            )
        }),
        // The name becomes part of a path, so it has to be one that was found there.
        GenerationAction::Specialisation(name) => (!generation.specialisations.contains(name))
            .then(|| {
                format!(
                    "Generation {} has no specialisation \"{name}\".",
                    generation.id
                )
            }),
        GenerationAction::Compare
        | GenerationAction::Switch
        | GenerationAction::Test
        | GenerationAction::Boot => None,
    }
}

fn system_version(target: &Path) -> Option<String> {
    ["nixos-version", "darwin-version", "hm-version"]
        .iter()
        .find_map(|file| std::fs::read_to_string(target.join(file)).ok())
        .map(|text| text.trim().to_owned())
}

fn canonical(path: &Path) -> Option<PathBuf> {
    path.canonicalize().ok()
}

#[must_use = "only reads the profiles, nothing is activated"]
pub(super) fn list_generations(profile: &Path) -> Vec<Generation> {
    generations_in(profile, &Pointers::read(profile))
}

pub(super) fn generation_by_id(profile: &Path, id: u32) -> Option<Generation> {
    let link = generations_of(profile)
        .into_iter()
        .find(|link| number(link) == Some(id))?;

    generation(&link, &Pointers::read(profile))
}

fn generations_in(profile: &Path, pointers: &Pointers) -> Vec<Generation> {
    let generations: Vec<Generation> = generations_of(profile)
        .iter()
        .filter_map(|link| generation(link, pointers))
        .collect();

    log::debug!(
        "generations: {} listed of {}, current {:?}, running {:?}",
        generations.len(),
        profile.display(),
        generations
            .iter()
            .find(|generation| generation.current)
            .map(|generation| generation.id),
        generations
            .iter()
            .find(|generation| generation.running)
            .map(|generation| generation.id),
    );
    generations
}

fn generation(link: &Link, pointers: &Pointers) -> Option<Generation> {
    let id = number(link)?;

    let Some(target) = canonical(&link.path) else {
        log::debug!("generation {id}: {} is dangling", link.path.display());
        return None;
    };

    let specialisations = specialisations(&target);
    let specialisation_of = |pointer: &PathBuf| {
        specialisations
            .iter()
            .find(|special| {
                canonical(&target.join("specialisation").join(special)).as_ref() == Some(pointer)
            })
            .cloned()
    };

    let running_specialisation = pointers.running.as_ref().and_then(specialisation_of);

    // A boot entry of a specialisation points `/run/booted-system` at it, not at the generation it belongs to.
    let booted = pointers
        .booted
        .as_ref()
        .is_some_and(|booted| *booted == target || specialisation_of(booted).is_some());

    Some(Generation {
        id,
        date: link.modified,
        version: system_version(&target).or_else(|| {
            log::debug!("generation {id}: no nixos-version or darwin-version");
            None
        }),
        kernel: kernel_name(&target),
        current: pointers.current == Some(id),
        running: pointers.running.as_ref() == Some(&target) || running_specialisation.is_some(),
        running_specialisation,
        specialisations,
        booted,
        path: target,
    })
}

fn specialisations(system: &Path) -> Vec<String> {
    let dir = system.join("specialisation");

    list(&dir).map_or_else(Vec::new, |entries| {
        readable(entries, &dir)
            .map(|special| special.file_name().to_string_lossy().into_owned())
            .collect()
    })
}

fn kernel_name(system: &Path) -> Option<String> {
    let kernel = std::fs::read_link(system.join("kernel")).ok()?;
    let package = kernel.parent()?.file_name()?.to_string_lossy().into_owned();
    let (_, name) = package.split_once('-')?;
    let version = name
        .split('-')
        .skip_while(|part| !part.starts_with(|ch: char| ch.is_ascii_digit()))
        .collect::<Vec<_>>()
        .join("-");

    Some(if version.is_empty() {
        name.to_owned()
    } else {
        format!("Linux {version}")
    })
}

#[cfg(test)]
mod tests;
