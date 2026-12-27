use std::sync::Arc;

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_flake::lock::LockedInput;
use drakeflake_flake::{FlakeReference, Offer, local_flake_dir};
use drakeflake_state::FlakeModule;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::hub::checkup::inputs::{AddingMsg, After, InputPlan, InputRequest, PlanFailure};
use crate::hub::{Hub, Outcome, Request, Unanswered, checkup};
use crate::models::file_changes::change_rows;

#[derive(Default)]
pub struct Adding {
    request: Request,
    offer: Option<Offer>,
    plan: Option<InputPlan>,
    done: bool,
    lines: String,
    used: Vec<String>,
}

/// `modules` are `<output>:<name>` in QML.
#[derive(Deserialize)]
struct Chosen {
    name: String,
    follows: Vec<String>,
    modules: Vec<String>,
}

impl Adding {
    pub fn handle(&mut self, message: AddingMsg) {
        match message {
            AddingMsg::Offered(reply) => {
                if let Some(offer) = self.request.answer(reply) {
                    self.offer = Some(offer);
                }
            }
            AddingMsg::Planned(reply) => match self.request.settle(reply) {
                Some(((), Ok(plan))) => self.plan = Some(plan),
                Some(((), Err(error))) => {
                    self.request.fail((), &error);

                    match error {
                        Unanswered::Failed(PlanFailure::ByHand(lines)) => self.lines = lines,
                        Unanswered::Failed(PlanFailure::Used(files)) => self.used = files,
                        Unanswered::Failed(_)
                        | Unanswered::NoTarget
                        | Unanswered::Stopped
                        | Unanswered::Crashed => {}
                    }
                }
                None => {}
            },
            AddingMsg::Applied(Outcome::Succeeded) => self.done = true,
            AddingMsg::Applied(Outcome::Failed | Outcome::Cancelled) => self.request.fail(
                (),
                &"The files were not changed. See the Console for details.",
            ),
        }
    }

    pub fn look_up(&mut self, hub: &Arc<Hub>, reference: &str) {
        self.stop();

        match reference.parse::<FlakeReference>() {
            Ok(reference) => self
                .request
                .ask((), checkup::inputs::look_up(hub, reference)),
            Err(error) => self.request.fail((), &error),
        }
    }

    pub fn plan(&mut self, hub: &Arc<Hub>, chosen: &Value) {
        self.forget_plan();

        match self.chosen(chosen) {
            Ok(request) => self
                .request
                .ask((), checkup::inputs::plan_new(hub, request)),
            Err(error) => self.request.fail((), &error),
        }
    }

    pub fn plan_removal(&mut self, hub: &Arc<Hub>, name: String) {
        self.stop();
        self.request
            .ask((), checkup::inputs::plan_removal(hub, name));
    }

    pub fn apply(&mut self, hub: &Arc<Hub>) {
        if let Some(plan) = self.plan.clone()
            && let Err(error) = checkup::inputs::apply(hub, plan)
        {
            self.request.fail((), &error);
        }
    }

    pub fn stop(&mut self) {
        self.request.reset();
        *self = Self::default();
    }

    pub fn forget_plan(&mut self) {
        let offer = self.offer.take();
        self.stop();
        self.offer = offer;
    }

    fn chosen(&self, chosen: &Value) -> Result<InputRequest, String> {
        let offer = self.offer.as_ref().ok_or("Read a flake first.")?;
        let chosen = Chosen::deserialize(chosen).map_err(|error| error.to_string())?;

        let modules = chosen
            .modules
            .iter()
            .map(|module| format!("{}:{module}", chosen.name).parse::<FlakeModule>())
            .collect::<Result<_, _>>()
            .map_err(|error| error.to_string())?;

        Ok(InputRequest {
            name: chosen.name,
            reference: offer.reference.clone(),
            follows: chosen.follows,
            modules,
        })
    }

    pub fn json(&self, flake: &str, inputs: &[LockedInput]) -> Value {
        let dir = local_flake_dir(flake);

        let used: Vec<Value> = dir
            .iter()
            .flat_map(|dir| {
                self.used
                    .iter()
                    .map(|file| json!({ "file": file, "path": dir.join(file) }))
            })
            .collect();

        json!({
            "running": self.request.is_running(),
            "offer": self.offer.as_ref().map(|offer| offered(offer, inputs)),
            "plan": self.plan.as_ref().map(planned),
            "flake_file": dir.as_ref().map(|dir| dir.join(FLAKE_FILE)),
            "done": self.done,
            "error": self.request.error(),
            "lines": self.lines,
            "used": used,
        })
    }
}

fn offered(offer: &Offer, inputs: &[LockedInput]) -> Value {
    let follows: Vec<&String> = offer
        .inputs
        .iter()
        .filter(|name| inputs.iter().any(|input| input.name == **name))
        .collect();

    json!({
        "reference": offer.reference,
        "name": offer.reference.suggested_name(),
        "description": offer.description,
        "last_modified": offer.last_modified,
        "inputs": offer.inputs,
        "follows": follows,
        "outputs": offer.outputs,
        "unread": offer.unread,
    })
}

fn planned(plan: &InputPlan) -> Value {
    let modules: Vec<String> = match &plan.after {
        After::Stage(modules) => modules
            .iter()
            .map(|module| format!("{}.{}", module.kind(), module.name()))
            .collect(),
        After::Drop => Vec::new(),
    };

    json!({
        "name": plan.name,
        "removes": plan.after == After::Drop,
        "changes": change_rows(plan.changes.files()),
        "modules": modules,
        "refusal": plan.refusal,
    })
}

#[cfg(test)]
pub mod tests;
