//! Settings in the files that the user wrote. A change is shown first and written on request.

mod adopting;
mod entry;
mod error;
mod files;
mod lists;
mod moving;
mod place;
mod placing;
mod plan;
mod planning;
mod typed;
mod values;

use std::path::PathBuf;
use std::sync::Arc;

pub use adopting::Adoption;
use drakeflake_flake::Nix;
use drakeflake_render::OptionName;
pub use entry::{EntryPlace, EntryRequest, OwnEntry, look as look_at_entries};
pub use error::OwnFileError;
use files::Files;
pub use files::Hosts;
#[cfg(test)]
pub use lists::{Holder, ListPlace};
pub use lists::{ListChange, ListEdit, ListPlaces, ListQuery, look_for_lists};
pub use moving::MoveTarget;
pub use place::Place;
use place::place;
pub use placing::{Placement, list as list_places};
pub use typed::Typed;

use super::changeset::{self, ChangeSet, Progress, Verdict, flake_folder};
use super::job::Job;
use super::operations::{Operation, Outcome};
use super::{Hub, HubError, Reply, Ticket, UpgradeMsg};

#[derive(Debug)]
pub enum OwnFilesMsg {
    /// Another flake or host is loading.
    Reset,
    Looked {
        option: OptionName,
        places: Vec<Place>,
    },
    Targets(Reply<Vec<MoveTarget>, OwnFileError>),
    Planned(Reply<Box<OwnPlan>, OwnFileError>),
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
    Lists(Reply<ListPlaces, OwnFileError>),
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

#[derive(Debug, Clone, Default)]
pub struct OwnPlan {
    pub changes: ChangeSet,
    /// Who imports each file of the user in `changes`.
    pub hosts: Vec<Hosts>,
    pub notes: Vec<String>,
}

pub fn look(hub: &Arc<Hub>, option: OwnOption, files: Vec<PathBuf>) {
    adopting::look(hub, option.clone(), files.clone());

    hub.tell_about_target("own-places", move |job, _| {
        let Ok(dir) = flake_folder(&job.hub) else {
            return;
        };

        let own = Files::look(dir);

        let places = files
            .into_iter()
            .map(|file| place(&own, &option, file))
            .collect();

        job.post(|mail| {
            mail.own_files.post(OwnFilesMsg::Looked {
                option: option.name,
                places,
            });
        });
    });
}

pub fn list_targets(hub: &Arc<Hub>, option: OptionName) -> Ticket {
    hub.ask_about_target(
        "move-targets",
        move |job, _| moving::targets(&job.hub, &job.nix, &option),
        |mail, reply| mail.own_files.post(OwnFilesMsg::Targets(reply)),
    )
}

pub fn plan(hub: &Arc<Hub>, request: Request) -> Ticket {
    hub.ask_about_target(
        "plan-own-files",
        move |job, _| planned(&job.hub, &job.nix, request).map(Box::new),
        |mail, reply| mail.own_files.post(OwnFilesMsg::Planned(reply)),
    )
}

fn planned(hub: &Hub, nix: &Nix, request: Request) -> Result<OwnPlan, OwnFileError> {
    match request {
        Request::Change {
            option,
            file,
            input,
        } => plan::change(hub, nix, &option, &file, &input),
        Request::Move { option, file } => moving::plan(hub, nix, &option, &file),
        Request::Rename(renamings) => plan::rename(hub, nix, &renamings),
        Request::Remove { option, file } => values::remove(hub, nix, &option, &file),
        Request::Rewrite { option, file, text } => values::rewrite(hub, nix, &option, &file, &text),
        Request::Place { placement, file } => placing::plan(hub, nix, &placement, &file),
        Request::Adopt { option, file } => adopting::plan(hub, nix, &option, &file),
        Request::Entry(request) => entry::plan(hub, nix, &request),
        Request::List(change) => lists::plan(hub, nix, &change),
    }
}

pub fn write(hub: &Arc<Hub>, set: ChangeSet, direction: Direction) -> Result<(), HubError> {
    let job = Job::of_target(hub);

    changeset::write(hub, Operation::OwnFiles, set, move |_, progress| {
        job.post(|mail| {
            let is_written = matches!(progress, Progress::Written(Outcome::Succeeded));

            mail.own_files.post(match progress {
                Progress::Written(outcome) => OwnFilesMsg::Written(direction, outcome),
                Progress::Verified(verdict) => OwnFilesMsg::Verified(verdict),
            });

            if is_written {
                mail.upgrade.post(UpgradeMsg::Outdated);
            }
        });
    })
}

#[cfg(test)]
mod tests;
