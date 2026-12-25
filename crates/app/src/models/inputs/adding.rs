use std::sync::Arc;

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_exec::CancelToken;
use drakeflake_flake::lock::LockedInput;
use drakeflake_flake::{FlakeReference, Offer, local_flake_dir};
use drakeflake_state::FlakeModule;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::hub::checkup::inputs::{AddingMsg, After, InputPlan, InputRequest, PlanFailure};
use crate::hub::{Hub, Outcome};
use crate::models::checkup::change_rows;

#[derive(Default)]
pub struct Adding {
    running: Option<CancelToken>,
    offer: Option<Offer>,
    plan: Option<InputPlan>,
    done: bool,
    error: String,
    lines: String,
}

/// `modules` are `<output>:<name>` in QML.
#[derive(Deserialize)]
struct Chosen {
    name: String,
    follows: Vec<String>,
    modules: Vec<String>,
}

impl Adding {
    /// Whether `flake.nix` changed.
    pub fn handle(&mut self, message: AddingMsg) -> bool {
        if matches!(message, AddingMsg::Stopped) {
            if self.running.take_if(|token| token.is_cancelled()).is_some() {
                "The flake was read again in the meantime. Try again.".clone_into(&mut self.error);
            }

            return false;
        }

        self.running = None;

        match message {
            AddingMsg::Stopped => {}
            AddingMsg::Offered(Ok(offer)) => self.offer = Some(offer),
            AddingMsg::Offered(Err(error)) => self.error = error.to_string(),
            AddingMsg::Planned(Ok(plan)) => self.plan = Some(plan),
            AddingMsg::Planned(Err(failure)) => {
                self.error = failure.to_string();

                if let PlanFailure::ByHand(lines) = failure {
                    self.lines = lines;
                }
            }
            AddingMsg::Applied(Outcome::Succeeded) => {
                self.done = true;
                return true;
            }
            AddingMsg::Applied(Outcome::Failed | Outcome::Cancelled) => {
                "The files were not changed. See the Console for details."
                    .clone_into(&mut self.error);
            }
        }

        false
    }

    pub fn look_up(&mut self, hub: &Arc<Hub>, reference: &str) {
        self.stop();

        match reference.parse::<FlakeReference>() {
            Ok(reference) => self.running = Some(hub.look_up_flake(reference)),
            Err(error) => self.error = error.to_string(),
        }
    }

    pub fn plan(&mut self, hub: &Arc<Hub>, chosen: &Value) {
        self.forget_plan();

        match self.request(chosen) {
            Ok(request) => self.running = Some(hub.plan_input(request)),
            Err(error) => self.error = error,
        }
    }

    pub fn plan_removal(&mut self, hub: &Arc<Hub>, name: String) {
        self.stop();
        self.running = Some(hub.plan_input_removal(name));
    }

    pub fn apply(&mut self, hub: &Arc<Hub>) {
        if let Some(plan) = self.plan.clone()
            && let Err(error) = hub.change_inputs(plan)
        {
            self.error = error.to_string();
        }
    }

    pub fn stop(&mut self) {
        if let Some(token) = &self.running {
            token.cancel();
        }

        *self = Self::default();
    }

    pub fn forget_plan(&mut self) {
        let offer = self.offer.take();
        self.stop();
        self.offer = offer;
    }

    fn request(&self, chosen: &Value) -> Result<InputRequest, String> {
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
        json!({
            "running": self.running.is_some(),
            "offer": self.offer.as_ref().map(|offer| offered(offer, inputs)),
            "plan": self.plan.as_ref().map(planned),
            "flake_file": local_flake_dir(flake).map(|dir| dir.join(FLAKE_FILE)),
            "done": self.done,
            "error": self.error,
            "lines": self.lines,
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
        "changes": change_rows(&plan.changes),
        "modules": modules,
        "refusal": plan.refusal,
    })
}

#[cfg(test)]
mod tests;
