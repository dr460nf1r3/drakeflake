//! The machine started an older generation than its default one: what differs, and which saves led there.

pub(super) mod record;
pub mod undo;

use core::convert::Infallible;
use core::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_closure::{OlderStart, generations_of, number, system_profile};
use drakeflake_exec::Context;
use drakeflake_flake::Target;
use drakeflake_fleet::StorePath;
use drakeflake_git::{Commits, Repository, Revision};
use drakeflake_impact::{Impact, Systems};
use record::{Save, SaveFile, in_effect};
use undo::{Refusal, Review};

use super::generations::{Generation, generation_by_id};
use super::preview::is_this_machine;
use super::{Hub, Mode, Reply, Ticket};

/// Stands for `/` in the self-test, whose generations are none of this machine.
const ROOT: &str = "DRAKEFLAKE_RESCUE_ROOT";

#[derive(Debug)]
pub enum RescueMsg {
    /// Another flake or host is loading.
    Reset,
    Loaded(Reply<Option<Box<Rescue>>, Infallible>),
    Impact(Reply<Box<Impact>, NotCompared>),
    Review(Reply<Review, Refusal>),
    /// The error is empty after a cancel.
    Undone(Result<(), String>),
}

#[derive(Debug, Clone)]
pub struct Rescue {
    pub start: OlderStart,
    pub asked: bool,
    pub started: Option<Generation>,
    pub default: Option<Generation>,
    /// Saves since the started generation that are still in effect, the newest first.
    pub saves: Vec<ListedSave>,
    /// Commits from between the two generations that no save of the app made.
    pub others: Vec<Revision>,
    /// The commits that the two generations came from.
    pub commits: Option<(String, String)>,
}

#[derive(Debug, Clone)]
pub struct ListedSave {
    /// Without a subject and a date when git no longer knows it.
    pub commit: Revision,
    pub body: String,
    pub in_default: bool,
}

#[derive(Debug)]
pub struct NotCompared;

impl fmt::Display for NotCompared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Nix could not compare the two generations.")
    }
}

impl core::error::Error for NotCompared {}

pub fn load(hub: &Arc<Hub>) -> Ticket {
    hub.ask_about_target(
        "rescue",
        |job, target| {
            let root = root();
            let bootable = job
                .hub
                .capabilities()
                .generation_modes
                .contains(&Mode::Boot);

            let start = OlderStart::read(&root)
                .filter(|_| bootable)
                .filter(|_| is_stand_in(&root) || is_this_machine(&job.nix, target));

            Ok(start.map(|start| {
                let saves = target
                    .local_dir()
                    .zip(SaveFile::for_hub(job.hub.caches()))
                    .map(|(dir, file)| file.of(&dir, target.host.as_str()))
                    .unwrap_or_default();

                let asked = start.was_asked();
                Box::new(Rescue {
                    asked,
                    ..explained(job.nix.context(), &root, start, target, &saves)
                })
            }))
        },
        |mail, reply| mail.rescue.post(RescueMsg::Loaded(reply)),
    )
}

/// Reads the closures of both systems, which takes a moment.
pub fn load_impact(hub: &Arc<Hub>, start: &OlderStart) -> Ticket {
    let path = |system: &Path| system.to_str()?.parse::<StorePath>().ok();
    let compared = path(&start.system).zip(path(&start.default_system));

    hub.ask_about_target(
        "rescue-impact",
        move |job, _| {
            let (running, built) = compared.ok_or(NotCompared)?;
            let systems = Systems {
                running: &running,
                built: &built,
                run: &root().join("run"),
            };

            Impact::of(job.nix.context(), systems, None)
                .map(Box::new)
                .ok_or(NotCompared)
        },
        |mail, reply| mail.rescue.post(RescueMsg::Impact(reply)),
    )
}

fn explained(
    context: &Context,
    root: &Path,
    start: OlderStart,
    target: &Target,
    saves: &[Save],
) -> Rescue {
    let profile = system_profile(root);
    let started = generation_by_id(&profile, start.generation);
    let default = generation_by_id(&profile, start.default_generation);
    let dir = target.local_dir().unwrap_or_default();
    let repository = Repository::at(context, &dir);

    let listed = in_effect(saves, &systems_since(&profile, &start))
        .into_iter()
        .map(|save| ListedSave {
            commit: repository
                .revision(&save.commit)
                .unwrap_or_else(|| Revision::unknown(&save.commit)),
            body: repository.body_of(&save.commit).unwrap_or_default(),
            in_default: save.system.as_ref() == Some(&start.default_system),
        })
        .collect();

    let dates = started
        .as_ref()
        .and_then(|generation| generation.date)
        .zip(default.as_ref().and_then(|generation| generation.date));

    let mut others = dates
        .and_then(|(from, to)| repository.commits(Commits::Between(from, to)))
        .unwrap_or_default();

    others.retain(|commit| !saves.iter().any(|save| save.commit == commit.hash));

    let newest_in = |system: &Path| {
        saves
            .iter()
            .rfind(|save| save.system.as_deref() == Some(system))
            .map(|save| save.commit.clone())
    };

    Rescue {
        asked: false,
        saves: listed,
        others,
        commits: newest_in(&start.system).zip(newest_in(&start.default_system)),
        started,
        default,
        start,
    }
}

/// The systems of the generations after the started one, up to the default one.
fn systems_since(profile: &Path, start: &OlderStart) -> Vec<PathBuf> {
    let since = start.generation + 1..=start.default_generation;

    generations_of(profile)
        .iter()
        .filter(|link| number(link).is_some_and(|id| since.contains(&id)))
        .filter_map(|link| link.path.canonicalize().ok())
        .filter(|system| *system != start.system)
        .collect()
}

pub(super) fn root() -> PathBuf {
    std::env::var_os(ROOT).map_or_else(|| PathBuf::from("/"), PathBuf::from)
}

fn is_stand_in(root: &Path) -> bool {
    root != Path::new("/")
}

#[cfg(test)]
mod tests;
