mod entry;
mod lists;
mod places;
mod rows;

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_render::OptionName;
use entry::{OwnEntries, read, request_of};
use lists::Lists;
use places::{placement_of, renamings_of};
use qtbridge::qobject;
use rows::{outcome, place_entry, plan_rows};
use serde_json::{Map, Value, json};

use crate::hub::changeset::{ChangeSet, Verdict};
use crate::hub::ownfiles::{
    Adoption, Direction, MoveTarget, OwnFilesMsg, OwnOption, OwnPlan, Place, Placement,
    Request as Change,
};
use crate::hub::{Hub, Outcome, Request, ownfiles};
use crate::models::vec_model::handle_all;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
enum Stage {
    #[default]
    Idle,
    Writing,
    Checking,
    Checked(Verdict),
    NotWritten,
    Undone,
}

#[derive(Default)]
pub struct OwnFilesModel {
    hub: Arc<Hub>,
    /// The option of the page. Two looks run side by side, so an older one can answer last.
    asked: OptionName,
    looked: Option<(OptionName, Vec<Place>)>,
    entries: OwnEntries,
    listing: Request,
    targets: Vec<MoveTarget>,
    planning: Request,
    plan: Option<OwnPlan>,
    stage: Stage,
    /// The last change, for its undo.
    written: Option<ChangeSet>,
    /// The typed value that the listed files are for. `None` for a move.
    placement: Option<Placement>,
    adoption: Option<Adoption>,
    lists: Lists,
}

impl OwnFilesModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn reset(&mut self) {
        *self = Self {
            hub: Arc::clone(&self.hub),
            ..Self::default()
        };
    }

    fn handle(&mut self, message: OwnFilesMsg) {
        match message {
            OwnFilesMsg::Reset => self.reset(),
            OwnFilesMsg::Looked { option, places } if option == self.asked => {
                self.looked = Some((option, places));
            }
            OwnFilesMsg::Adoptable { option, adoption } if option == self.asked => {
                self.adoption = adoption;
            }
            OwnFilesMsg::Looked { option, places: _ }
            | OwnFilesMsg::Adoptable {
                option,
                adoption: _,
            } => {
                log::debug!("dropping what an older page asked about {option}");
            }
            OwnFilesMsg::Targets(reply) => {
                if let Some(targets) = self.listing.answer(reply) {
                    self.targets = targets;
                }
            }
            OwnFilesMsg::Planned(reply) => {
                if let Some(plan) = self.planning.answer(reply) {
                    self.plan = Some(*plan);
                }
            }
            OwnFilesMsg::Written(direction, outcome) => self.on_written(direction, outcome),
            OwnFilesMsg::Verified(verdict) => self.stage = Stage::Checked(verdict),
            OwnFilesMsg::Entries { key, places } => self.entries.put(key, places),
            OwnFilesMsg::Lists(reply) => self.lists.found(reply),
        }
    }

    fn on_written(&mut self, direction: Direction, outcome: Outcome) {
        self.looked = None;
        self.adoption = None;
        self.entries = OwnEntries::default();

        match (direction, outcome) {
            (Direction::Forward, Outcome::Succeeded) => self.stage = Stage::Checking,
            (Direction::Back, Outcome::Succeeded) => {
                self.stage = Stage::Undone;
                self.written = None;
            }
            (Direction::Forward | Direction::Back, Outcome::Failed | Outcome::Cancelled) => {
                self.stage = Stage::NotWritten;
                self.written = None;
            }
        }
    }

    fn stop_planning(&mut self) {
        self.planning.reset();
        self.plan = None;
    }

    fn request(&mut self, change: Change) {
        self.stop_planning();
        self.stage = Stage::Idle;
        self.planning.ask((), ownfiles::plan(&self.hub, change));
        self.state_changed();
    }

    fn write(&mut self, set: ChangeSet, direction: Direction) -> bool {
        match ownfiles::write(&self.hub, set.clone(), direction) {
            Ok(()) => {
                self.written = Some(set);
                self.stage = Stage::Writing;
                true
            }
            Err(error) => {
                self.planning.fail((), &error);
                false
            }
        }
    }

    /// By file, what can be done with the setting there.
    fn places(&self) -> Value {
        let places = self.looked.iter().flat_map(|(_, places)| places);
        Value::Object(places.map(place_entry).collect::<Map<_, _>>())
    }
}

#[qobject]
impl OwnFilesModel {
    qproperty!("view", Read = view, Notify = state_changed);

    pub fn view(&self) -> Value {
        json!({
            "option": self.looked.as_ref().map_or("", |(option, _)| option.as_str()),
            "places": self.places(),
            "entries": self.entries.view(),
            "listing": self.listing.is_running(),
            "targets": self.targets,
            "targetsError": self.listing.error(),
            "planning": self.planning.is_running(),
            "plan": self.plan.as_ref().map_or_else(|| json!([]), plan_rows),
            "notes": self.plan.as_ref().map_or_else(|| json!([]), |plan| json!(plan.notes)),
            "moves": self.plan.as_ref().is_some_and(|plan| plan.changes.is_move()),
            "error": self.planning.error(),
            "outcome": outcome(&self.stage),
            "adoption": self.adoption_view(),
            "written": self.written.iter().flat_map(ChangeSet::checks).map(|check| check.option.as_str()).collect::<Vec<_>>(),
            "lists": self.lists.view(),
        })
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().own_files.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    /// Asks what can be done with the setting of the option in each file.
    #[qslot]
    pub fn look_at(&mut self, option: String, type_name: String, files: Vec<String>) {
        let option = OwnOption {
            name: option.into(),
            type_name,
        };

        self.asked = option.name.clone();

        ownfiles::look(
            &self.hub,
            option,
            files.into_iter().map(PathBuf::from).collect(),
        );
    }

    #[qslot]
    pub fn look_at_entries(&self, key: String, entries: Value) {
        if let Some(entries) = read(entries) {
            ownfiles::look_at_entries(&self.hub, key, entries);
        }
    }

    #[qslot]
    pub fn list_targets(&mut self, option: String) {
        self.want(None);
        self.listing
            .ask((), ownfiles::list_targets(&self.hub, option.into()));
        self.state_changed();
    }

    #[qslot]
    pub fn list_places(&mut self, setting: Value) {
        match placement_of(&setting) {
            Ok(placement) => {
                self.want(Some(placement.clone()));
                self.listing
                    .ask((), ownfiles::list_places(&self.hub, placement));
            }
            Err(error) => {
                self.want(None);
                self.listing.fail((), &error);
            }
        }

        self.state_changed();
    }

    /// `places` are written like those of the staged packages.
    #[qslot]
    pub fn look_for_lists(&mut self, attr: String, places: Vec<String>, add: bool) {
        self.lists.look(&self.hub, attr, places, add);
        self.state_changed();
    }

    #[qslot]
    pub fn plan_change(&mut self, option: String, type_name: String, file: String, input: String) {
        self.request(Change::Change {
            option: OwnOption {
                name: option.into(),
                type_name,
            },
            file: file.into(),
            input,
        });
    }

    #[qslot]
    pub fn plan_move(&mut self, option: String, file: String) {
        self.request(match self.placement.clone() {
            Some(placement) => Change::Place { placement, file },
            None => Change::Move {
                option: option.into(),
                file,
            },
        });
    }

    #[qslot]
    pub fn plan_adoption(&mut self) {
        if let Some(adoption) = self.adoption.clone() {
            self.request(Change::Adopt {
                option: adoption.option,
                file: adoption.file,
            });
        }
    }

    #[qslot]
    pub fn plan_renames(&mut self, renamings: Value) {
        self.request(Change::Rename(renamings_of(&renamings)));
    }

    #[qslot]
    pub fn plan_removal(&mut self, option: String, file: String) {
        self.request(Change::Remove {
            option: option.into(),
            file: file.into(),
        });
    }

    #[qslot]
    pub fn plan_expression(&mut self, option: String, file: String, text: String) {
        self.request(Change::Rewrite {
            option: option.into(),
            file: file.into(),
            text,
        });
    }

    #[qslot]
    pub fn plan_entry(&mut self, action: String, entry: Value) {
        if let Some(request) = request_of(&action, entry) {
            self.request(Change::Entry(request));
        }
    }

    #[qslot]
    pub fn plan_list(&mut self, option: String, file: String) {
        if let Some(change) = self.lists.change(option, file) {
            self.request(Change::List(change));
        }
    }

    #[qslot]
    pub fn apply_plan(&mut self) {
        if let Some(plan) = self.plan.take() {
            self.planning.clear_error();

            if !self.write(plan.changes.clone(), Direction::Forward) {
                self.plan = Some(plan);
            }
        }

        self.state_changed();
    }

    #[qslot]
    pub fn undo(&mut self) {
        if let Some(set) = self.written.clone() {
            self.write(set.reversed(), Direction::Back);
        }

        self.state_changed();
    }

    #[qslot]
    pub fn drop_plan(&mut self) {
        self.stop_planning();
        self.state_changed();
    }

    #[qslot]
    pub fn dismiss(&mut self) {
        self.listing.reset();

        if !matches!(self.stage, Stage::Writing | Stage::Checking) {
            self.stage = Stage::Idle;
            self.written = None;
        }

        self.state_changed();
    }
}

#[cfg(test)]
mod tests;
