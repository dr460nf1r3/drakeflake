mod entry;
mod lists;
mod places;
mod rows;

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_render::OptionName;
use entry::{OwnEntries, read, request_of};
use lists::Lists;
use places::{placement_of, renamings_of};
use qtbridge::qobject;
use rows::{outcome, place_entry, plan_rows};
use serde_json::{Map, Value, json};

use crate::hub::changeset::{ChangeSet, Verdict};
use crate::hub::ownfiles::{
    Adoption, Direction, MoveTarget, OwnFilesMsg, OwnOption, OwnPlan, Place, Placement, Request,
};
use crate::hub::{Hub, Outcome, PlanNumber};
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
    wanted: OptionName,
    listing: Option<CancelToken>,
    targets: Vec<MoveTarget>,
    targets_error: String,
    planning: Option<CancelToken>,
    plan_number: PlanNumber,
    plan: Option<OwnPlan>,
    error: String,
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
        self.stop_planning();

        *self = Self {
            hub: Arc::clone(&self.hub),
            plan_number: self.plan_number,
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
            OwnFilesMsg::Targets {
                option: _,
                result: Err(error),
            } if error.is_cancelled() => {}
            OwnFilesMsg::Targets { option, result } if option == self.wanted => {
                self.listing = None;

                match result {
                    Ok(targets) => self.targets = targets,
                    Err(error) => self.targets_error = error.to_string(),
                }
            }
            OwnFilesMsg::Targets { option, result: _ } => {
                log::debug!("dropping the files for {option}");
            }
            OwnFilesMsg::Planned { number, result } if number == self.plan_number => {
                self.planning = None;

                match result {
                    Ok(plan) => self.plan = Some(*plan),
                    Err(error) => self.error = error.to_string(),
                }
            }
            OwnFilesMsg::Planned {
                number: _,
                result: _,
            } => log::debug!("dropping the plan of an older request"),
            OwnFilesMsg::Written(direction, outcome) => self.on_written(direction, outcome),
            OwnFilesMsg::Verified(verdict) => self.stage = Stage::Checked(verdict),
            OwnFilesMsg::Entries { key, places } => self.entries.put(key, places),
            OwnFilesMsg::Lists { query, result } => self.lists.found(&query, result),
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
        if let Some(token) = self.planning.take() {
            token.cancel();
        }

        self.plan = None;
        self.error.clear();
        self.plan_number = self.plan_number.next();
    }

    fn request(&mut self, request: Request) {
        self.stop_planning();
        self.stage = Stage::Idle;
        self.planning = Some(self.hub.plan_own_files(self.plan_number, request));
        self.state_changed();
    }

    fn write(&mut self, set: ChangeSet, direction: Direction) -> bool {
        match self.hub.write_own_files(set.clone(), direction) {
            Ok(()) => {
                self.written = Some(set);
                self.stage = Stage::Writing;
                true
            }
            Err(error) => {
                self.error = error.to_string();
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
            "listing": self.listing.is_some(),
            "targets": self.targets,
            "targetsError": self.targets_error,
            "planning": self.planning.is_some(),
            "plan": self.plan.as_ref().map_or_else(|| json!([]), plan_rows),
            "notes": self.plan.as_ref().map_or_else(|| json!([]), |plan| json!(plan.notes)),
            "moves": self.plan.as_ref().is_some_and(|plan| plan.changes.is_move()),
            "error": self.error,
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

        self.hub
            .look_at_own_files(option, files.into_iter().map(PathBuf::from).collect());
    }

    #[qslot]
    pub fn look_at_entries(&self, key: String, entries: Value) {
        if let Some(entries) = read(entries) {
            self.hub.look_at_own_entries(key, entries);
        }
    }

    #[qslot]
    pub fn list_targets(&mut self, option: String) {
        self.want(option.into(), None);
        self.listing = Some(self.hub.list_own_files(self.wanted.clone()));
        self.state_changed();
    }

    #[qslot]
    pub fn list_places(&mut self, setting: Value) {
        match placement_of(&setting) {
            Ok(placement) => {
                self.want(placement.name.clone(), Some(placement.clone()));
                self.listing = Some(self.hub.list_places(placement));
            }
            Err(error) => {
                self.want(OptionName::default(), None);
                self.targets_error = error.to_string();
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
        self.request(Request::Change {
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
            Some(placement) => Request::Place { placement, file },
            None => Request::Move {
                option: option.into(),
                file,
            },
        });
    }

    #[qslot]
    pub fn plan_adoption(&mut self) {
        if let Some(adoption) = self.adoption.clone() {
            self.request(Request::Adopt {
                option: adoption.option,
                file: adoption.file,
            });
        }
    }

    #[qslot]
    pub fn plan_renames(&mut self, renamings: Value) {
        self.request(Request::Rename(renamings_of(&renamings)));
    }

    #[qslot]
    pub fn plan_removal(&mut self, option: String, file: String) {
        self.request(Request::Remove {
            option: option.into(),
            file: file.into(),
        });
    }

    #[qslot]
    pub fn plan_expression(&mut self, option: String, file: String, text: String) {
        self.request(Request::Rewrite {
            option: option.into(),
            file: file.into(),
            text,
        });
    }

    #[qslot]
    pub fn plan_entry(&mut self, action: String, entry: Value) {
        if let Some(request) = request_of(&action, entry) {
            self.request(Request::Entry(request));
        }
    }

    #[qslot]
    pub fn plan_list(&mut self, option: String, file: String) {
        if let Some(change) = self.lists.change(option, file) {
            self.request(Request::List(change));
        }
    }

    #[qslot]
    pub fn apply_plan(&mut self) {
        if let Some(plan) = self.plan.take() {
            self.error.clear();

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
        if let Some(token) = self.listing.take() {
            token.cancel();
        }

        if !matches!(self.stage, Stage::Writing | Stage::Checking) {
            self.stage = Stage::Idle;
            self.written = None;
        }

        self.state_changed();
    }
}

#[cfg(test)]
mod tests;
