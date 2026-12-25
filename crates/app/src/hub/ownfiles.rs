//! Settings in the files that the user wrote. A change is shown first and written on request.

mod adopting;
mod entry;
mod error;
mod hosts;
mod lists;
mod moving;
mod place;
mod placing;
mod plan;
mod values;
mod verdict;
mod write;

use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use adopting::{Adoption, look as look_for_adoption};
use drakeflake_exec::CancelToken;
use drakeflake_render::OptionName;
use drakeflake_state::ManagedState;
pub use entry::{EntryPlace, EntryRequest, OwnEntry, look as look_at_entries};
pub use error::OwnFileError;
pub use hosts::Hosts;
#[cfg(test)]
pub use lists::ListPlace;
pub use lists::{ListChange, ListEdit, ListPlaces, ListQuery, look_for_lists};
pub use moving::MoveTarget;
pub(super) use moving::{generated_changes, load};
pub(super) use place::inside;
pub use place::{Place, place};
pub use placing::{Placement, list as list_places};
use verdict::Check;
pub use verdict::Verdict;

use super::checkup::{CheckupMsg, FileChange};
use super::ids::PlanNumber;
use super::operations::{Outcome, Reporting};
use super::{Hub, HubError, UpgradeMsg};

#[derive(Debug)]
pub enum OwnFilesMsg {
    Looked {
        option: OptionName,
        places: Vec<Place>,
    },
    Targets {
        option: OptionName,
        result: Result<Vec<MoveTarget>, OwnFileError>,
    },
    Planned {
        number: PlanNumber,
        result: Result<Box<OwnPlan>, OwnFileError>,
    },
    Written(Direction, Outcome),
    Verified(Verdict),
    Adoptable {
        option: OptionName,
        adoption: Option<Adoption>,
    },
    Entries {
        /// The page that asked.
        key: String,
        places: Vec<EntryPlace>,
    },
    Lists {
        query: ListQuery,
        result: Result<ListPlaces, OwnFileError>,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnOption {
    pub name: OptionName,
    pub type_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renaming {
    pub from: OptionName,
    pub to: OptionName,
    pub file: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Change {
        option: OwnOption,
        file: PathBuf,
        input: String,
    },
    Move {
        option: OptionName,
        /// Relative to the flake folder.
        file: String,
    },
    Rename(Vec<Renaming>),
    Remove {
        option: OptionName,
        file: PathBuf,
    },
    Rewrite {
        option: OptionName,
        file: PathBuf,
        /// Nix code for the whole value.
        text: String,
    },
    Place {
        placement: Placement,
        /// Relative to the flake folder.
        file: String,
    },
    Adopt {
        option: OwnOption,
        file: PathBuf,
    },
    Entry(EntryRequest),
    List(ListChange),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Back,
}

/// The settings that DrakeFlake manages, before and after one of them moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handover {
    pub before: ManagedState,
    pub after: ManagedState,
    pub generated: Vec<FileChange>,
}

#[derive(Debug, Clone, Default)]
pub struct OwnPlan {
    pub own: Vec<FileChange>,
    /// Who imports each file of `own`.
    pub hosts: Vec<Hosts>,
    pub handover: Option<Handover>,
    pub notes: Vec<String>,
    pub checks: Vec<Check>,
    /// Options whose values are read again.
    pub touched: Vec<OptionName>,
}

impl OwnPlan {
    #[must_use = "only turns the plan around"]
    pub fn reversed(self) -> Self {
        let back = |changes: Vec<FileChange>| {
            changes
                .into_iter()
                .map(|change| FileChange {
                    file: change.file,
                    before: change.after,
                    after: change.before,
                    diff: String::new(),
                })
                .collect()
        };

        Self {
            own: back(self.own),
            handover: self.handover.map(|handover| Handover {
                before: handover.after,
                after: handover.before,
                generated: back(handover.generated),
            }),
            checks: Vec::new(),
            ..self
        }
    }
}

fn flake_folder(hub: &Hub) -> Result<PathBuf, HubError> {
    hub.target()
        .and_then(|target| target.local_dir())
        .ok_or(HubError::NoLocalFlake)
}

pub fn look(hub: &Arc<Hub>, option: OwnOption, files: Vec<PathBuf>) {
    let epoch = hub.session().target_epoch();

    hub.spawn_background("own-places", move |hub, _| {
        let Ok(dir) = flake_folder(hub) else {
            return;
        };

        let places = files
            .into_iter()
            .map(|file| place(&dir, &option, file))
            .collect();

        hub.post_about_target(epoch, |mail| {
            mail.checkup.post(CheckupMsg::Own(OwnFilesMsg::Looked {
                option: option.name,
                places,
            }));
        });
    });
}

pub fn list_targets(hub: &Arc<Hub>, option: OptionName) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("move-targets", move |hub, nix| {
        let result = moving::targets(hub, nix, &option)
            .inspect_err(|error| log::info!("{option} stays in the generated file: {error}"));

        hub.post_about_target(epoch, |mail| {
            mail.checkup
                .post(CheckupMsg::Own(OwnFilesMsg::Targets { option, result }));
        });
    })
}

pub fn plan(hub: &Arc<Hub>, number: PlanNumber, request: Request) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("plan-own-files", move |hub, nix| {
        let result = match request {
            Request::Change {
                option,
                file,
                input,
            } => plan::change(hub, nix, &option, &file, &input),
            Request::Move { option, file } => moving::plan(hub, nix, &option, &file),
            Request::Rename(renamings) => plan::rename(hub, nix, &renamings),
            Request::Remove { option, file } => values::remove(hub, nix, &option, &file),
            Request::Rewrite { option, file, text } => {
                values::rewrite(hub, nix, &option, &file, &text)
            }
            Request::Place { placement, file } => placing::plan(hub, nix, &placement, &file),
            Request::Adopt { option, file } => adopting::plan(hub, nix, &option, &file),
            Request::Entry(request) => entry::plan(hub, nix, &request),
            Request::List(change) => lists::plan(hub, nix, &change),
        }
        .map(Box::new)
        .inspect_err(|error| log::info!("no change planned: {error}"));

        hub.post_about_target(epoch, |mail| {
            mail.checkup
                .post(CheckupMsg::Own(OwnFilesMsg::Planned { number, result }));
        });
    })
}

pub fn write(hub: &Arc<Hub>, plan: OwnPlan, direction: Direction) -> Result<(), HubError> {
    let dir = flake_folder(hub)?;
    let epoch = hub.session().target_epoch();

    hub.spawn_exclusive("own-files", Reporting::Shown, move |run| {
        let tell = |message| {
            run.hub()
                .post_about_target(epoch, |mail| mail.checkup.post(CheckupMsg::Own(message)));
        };

        let outcome = run.write_own(&dir, &plan, tell, |outcome| {
            OwnFilesMsg::Written(direction, outcome)
        });

        if outcome.is_success() {
            run.hub()
                .post_about_target(epoch, |mail| mail.upgrade.post(UpgradeMsg::Outdated));
        }

        outcome
    })
}

fn shown_name(dir: &Path, path: &Path) -> String {
    path.strip_prefix(dir).unwrap_or(path).display().to_string()
}

#[cfg(test)]
mod tests;
