mod entry;
mod lists;
mod places;
mod values;

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_render::OptionName;
use entry::OwnEntries;
use lists::Lists;
use serde_json::{Map, Value, json};

use super::change_row;
use crate::hub::ownfiles::{
    Adoption, Direction, MoveTarget, OwnFileError, OwnFilesMsg, OwnOption, OwnPlan, Place,
    Placement, Renaming, Request, Verdict,
};
use crate::hub::{Hub, Outcome, PlanNumber};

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
pub struct OwnFiles {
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
    written: Option<OwnPlan>,
    /// The typed value that the listed files are for. `None` for a move.
    placement: Option<Placement>,
    adoption: Option<Adoption>,
    lists: Lists,
}

impl OwnFiles {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    pub fn reset(&mut self) {
        self.stop_planning();

        *self = Self {
            hub: Arc::clone(&self.hub),
            plan_number: self.plan_number,
            ..Self::default()
        };
    }

    pub fn handle(&mut self, message: OwnFilesMsg) {
        match message {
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

    pub fn stop_planning(&mut self) {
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
    }

    fn write(&mut self, plan: OwnPlan, direction: Direction) -> bool {
        match self.hub.write_own_files(plan.clone(), direction) {
            Ok(()) => {
                self.written = Some(plan);
                self.stage = Stage::Writing;
                true
            }
            Err(error) => {
                self.error = error.to_string();
                false
            }
        }
    }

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
            "moves": self.plan.as_ref().is_some_and(|plan| plan.handover.is_some()),
            "error": self.error,
            "outcome": self.outcome(),
            "adoption": self.adoption_view(),
            "written": self.written.iter().flat_map(|plan| &plan.checks).map(|check| check.option.as_str()).collect::<Vec<_>>(),
            "lists": self.lists.view(),
        })
    }

    /// By file, what can be done with the setting there.
    fn places(&self) -> Value {
        let places = self.looked.iter().flat_map(|(_, places)| places);
        Value::Object(places.map(place_entry).collect::<Map<_, _>>())
    }

    fn outcome(&self) -> Value {
        let (state, option, detail) = match &self.stage {
            Stage::Idle => ("", "", ""),
            Stage::Writing => ("writing", "", ""),
            Stage::Checking => ("checking", "", ""),
            Stage::Checked(Verdict::AsWanted) => ("done", "", ""),
            Stage::Checked(Verdict::Different { option, value }) => {
                ("different", option.as_str(), value.as_str())
            }
            Stage::Checked(Verdict::Broken { option, error }) => {
                ("broken", option.as_str(), error.as_str())
            }
            Stage::Checked(Verdict::Remains { option, files }) => {
                ("remains", option.as_str(), files.as_str())
            }
            Stage::Checked(Verdict::Unknown(reason)) => ("unknown", "", reason.as_str()),
            Stage::NotWritten => ("failed", "", ""),
            Stage::Undone => ("undone", "", ""),
        };

        json!({ "state": state, "option": option, "detail": detail })
    }

    pub fn look_at(&mut self, option: String, type_name: String, files: Vec<String>) {
        let option = OwnOption {
            name: option.into(),
            type_name,
        };

        self.asked = option.name.clone();

        self.hub
            .look_at_own_files(option, files.into_iter().map(PathBuf::from).collect());
    }

    pub fn list_targets(&mut self, option: String) {
        self.want(option.into(), None);
        self.listing = Some(self.hub.list_own_files(self.wanted.clone()));
    }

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

    pub fn plan_move(&mut self, option: String, file: String) {
        self.request(match self.placement.clone() {
            Some(placement) => Request::Place { placement, file },
            None => Request::Move {
                option: option.into(),
                file,
            },
        });
    }

    pub fn plan_renames(&mut self, renamings: &Value) {
        let renamings = renamings
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|each| {
                let text = |key: &str| each.get(key)?.as_str();

                Some(Renaming {
                    from: text("from")?.into(),
                    to: text("to")?.into(),
                    file: text("file")?.into(),
                })
            })
            .collect();

        self.request(Request::Rename(renamings));
    }

    pub fn apply_plan(&mut self) {
        if let Some(plan) = self.plan.take() {
            self.error.clear();

            if !self.write(plan.clone(), Direction::Forward) {
                self.plan = Some(plan);
            }
        }
    }

    pub fn undo(&mut self) {
        if let Some(plan) = self.written.clone() {
            self.write(plan.reversed(), Direction::Back);
        }
    }

    pub fn dismiss(&mut self) {
        if let Some(token) = self.listing.take() {
            token.cancel();
        }

        if !matches!(self.stage, Stage::Writing | Stage::Checking) {
            self.stage = Stage::Idle;
            self.written = None;
        }
    }
}

fn place_entry(place: &Place) -> (String, Value) {
    let (input, refusal) = match &place.input {
        Ok(input) => (input.as_str(), String::new()),
        Err(error) => ("", error.to_string()),
    };

    (
        place.file.to_string_lossy().into_owned(),
        json!({
            "input": input,
            "refusal": refusal,
            "expression": place.expression,
            "removalRefusal": place.removal.as_ref().err(),
            "generated": matches!(place.input, Err(OwnFileError::Generated(_))),
        }),
    )
}

fn plan_rows(plan: &OwnPlan) -> Value {
    let own = plan
        .own
        .iter()
        .zip(&plan.hosts)
        .map(|(change, hosts)| with_hosts(change_row(change), &hosts.names, hosts.incomplete));

    let generated = plan
        .handover
        .iter()
        .flat_map(|handover| &handover.generated)
        .map(|change| with_hosts(change_row(change), &[], false));

    own.chain(generated).collect()
}

fn with_hosts(mut row: Value, names: &[String], incomplete: bool) -> Value {
    if let Some(fields) = row.as_object_mut() {
        fields.insert("hosts".to_owned(), json!(names.join(", ")));
        fields.insert("incomplete".to_owned(), json!(incomplete));
    }

    row
}

#[cfg(test)]
mod tests;
