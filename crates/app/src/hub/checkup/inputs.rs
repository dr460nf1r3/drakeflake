//! Adding and removing an input of `flake.nix`, with the modules the generated file imports from it.

pub mod refusal;

use core::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_checkup::{CheckupError, FLAKE_FILE, Fix, NewInput, users_of};
use drakeflake_exec::CancelToken;
use drakeflake_flake::lock::{is_input_name, read_lock};
use drakeflake_flake::{FlakeError, FlakeReference, Nix, Offer, read_offer, source_prefix};
use drakeflake_state::FlakeModule;
use refusal::{Refusal, refusal};

use super::{CheckupFailure, local_target, sources, texts};
use crate::hub::changeset::{
    self, Affects, ChangeSet, FileChange, FileError, Handover, Progress, load,
};
use crate::hub::ids::TargetEpoch;
use crate::hub::operations::Operation;
use crate::hub::setup::relative_to;
use crate::hub::{ChangesMsg, Hub, HubError, InputsMsg, Outcome};

#[derive(Debug)]
pub enum AddingMsg {
    Offered(Result<Offer, FlakeError>),
    Planned(Result<InputPlan, PlanFailure>),
    Applied(Outcome),
    /// A reload of the flake ends the work too.
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputRequest {
    pub name: String,
    pub reference: FlakeReference,
    pub follows: Vec<String>,
    pub modules: Vec<FlakeModule>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputPlan {
    pub name: String,
    pub changes: ChangeSet,
    pub after: After,
    /// Why the modules are left out. The input itself can still be added.
    pub refusal: Option<Refusal>,
}

/// What the staged changes learn once the files are written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum After {
    Stage(Vec<FlakeModule>),
    Drop,
}

#[derive(Debug)]
pub enum PlanFailure {
    Checkup(CheckupFailure),
    BadName,
    Taken(String),
    /// The lines to paste, since the file has a shape that is not edited.
    ByHand(String),
    /// The files that still use the input.
    Used(Vec<String>),
    Generated(String),
}

impl fmt::Display for PlanFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Checkup(error) => error.fmt(f),
            Self::BadName => f.write_str(
                "The name of an input starts with a letter, a digit or an underscore and has no spaces.",
            ),
            Self::Taken(name) => write!(f, "Your flake already has an input named {name}."),
            Self::ByHand(_) => f.write_str(
                "flake.nix is written in a way DrakeFlake does not edit. Add these lines to it yourself, and the name of the input to the arguments of outputs if they have no \"...\".",
            ),
            Self::Used(files) => write!(
                f,
                "The input is still used in {}. Remove it there first.",
                files.join(", ")
            ),
            Self::Generated(message) => {
                write!(f, "The generated file cannot be changed: {message}")
            }
        }
    }
}

impl core::error::Error for PlanFailure {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Checkup(error) => Some(error),
            Self::BadName
            | Self::Taken(_)
            | Self::ByHand(_)
            | Self::Used(_)
            | Self::Generated(_) => None,
        }
    }
}

impl From<CheckupFailure> for PlanFailure {
    fn from(error: CheckupFailure) -> Self {
        Self::Checkup(error)
    }
}

impl From<FileError> for PlanFailure {
    fn from(error: FileError) -> Self {
        Self::Checkup(error.into())
    }
}

impl From<CheckupError> for PlanFailure {
    fn from(error: CheckupError) -> Self {
        Self::Checkup(error.into())
    }
}

pub fn look_up(hub: &Arc<Hub>, reference: FlakeReference) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("read-flake", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("read-flake", format!("Reading {}…", reference.as_str()));

        let result = read_offer(nix, &reference)
            .inspect_err(|error| log::warn!("cannot read {}: {error}", reference.as_str()));

        post(hub, nix, epoch, AddingMsg::Offered(result));
    })
}

pub fn plan_new(hub: &Arc<Hub>, request: InputRequest) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("plan-input", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("plan-input", "Preparing the change of flake.nix…");

        post(
            hub,
            nix,
            epoch,
            AddingMsg::Planned(added(hub, nix, request)),
        );
    })
}

pub fn plan_removal(hub: &Arc<Hub>, name: String) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("plan-input", move |hub, nix| {
        post(hub, nix, epoch, AddingMsg::Planned(removed(hub, nix, name)));
    })
}

pub fn apply(hub: &Arc<Hub>, plan: InputPlan) -> Result<(), HubError> {
    let InputPlan {
        name,
        changes,
        after,
        refusal: _,
    } = plan;

    changeset::write(hub, Operation::FixFlake, changes, move |hub, progress| {
        let Progress::Written(outcome) = progress else {
            return;
        };

        if outcome.is_success() {
            hub.mail().changes.post(match &after {
                After::Stage(modules) => ChangesMsg::FlakeModules(modules.clone()),
                After::Drop => ChangesMsg::InputRemoved(name.clone()),
            });
        }

        hub.mail()
            .inputs
            .post(InputsMsg::Adding(AddingMsg::Applied(outcome)));
    })
}

fn post(hub: &Hub, nix: &Nix, epoch: TargetEpoch, message: AddingMsg) {
    // The page can ask for something else already, and would take this for the answer.
    let message = if nix.context().is_cancelled() {
        AddingMsg::Stopped
    } else {
        message
    };

    hub.post_about_target(epoch, |mail| mail.inputs.post(InputsMsg::Adding(message)));
}

fn added(hub: &Hub, nix: &Nix, request: InputRequest) -> Result<InputPlan, PlanFailure> {
    let (target, dir) = local_target(hub)?;
    let InputRequest {
        name,
        reference,
        follows,
        modules,
    } = request;

    if !is_input_name(&name) {
        return Err(PlanFailure::BadName);
    }

    if read_lock(&dir).is_ok_and(|inputs| inputs.iter().any(|input| input.name == name)) {
        return Err(PlanFailure::Taken(name));
    }

    let input = NewInput {
        name: name.clone(),
        url: reference.as_str().to_owned(),
        follows,
    };

    let before = read(&dir, FLAKE_FILE)?;
    let after = input
        .add_to(&before)
        .ok_or_else(|| PlanFailure::ByHand(input.lines()))?;

    let refusal = if modules.is_empty() {
        None
    } else {
        refusal(nix, &target, entry_in(hub, &dir).as_deref(), &modules)
    };

    Ok(InputPlan {
        name,
        changes: ChangeSet::new(
            vec![FileChange::new(
                nix.context(),
                FLAKE_FILE.to_owned(),
                before,
                after,
            )?],
            Affects::Anything,
        ),
        after: After::Stage(if refusal.is_some() {
            Vec::new()
        } else {
            modules
        }),
        refusal,
    })
}

/// The path of the generated file in the store copy of the flake.
fn entry_in(hub: &Hub, dir: &Path) -> Option<PathBuf> {
    let dir = dir.canonicalize().ok()?;
    let entry = hub.session().managed_file().ok()?;
    Some(source_prefix(&dir).join(relative_to(&entry, &dir)?))
}

fn removed(hub: &Hub, nix: &Nix, name: String) -> Result<InputPlan, PlanFailure> {
    let exec = nix.context();
    let (_, dir) = local_target(hub)?;
    let (before, after) = texts(exec, &dir, FLAKE_FILE, &[Fix::RemoveInput(name.clone())])?;

    let generated = without_modules(hub, nix, &dir, &name)
        .map_err(|error| PlanFailure::Generated(error.to_string()))?;

    let mut files = sources(exec, &dir);

    for file in &mut files {
        if file.name == FLAKE_FILE {
            file.text.clone_from(&after);
        }

        for change in generated.iter().flat_map(Handover::files) {
            if change.file == file.name {
                file.text.clone_from(&change.after);
            }
        }
    }

    let used: Vec<String> = users_of(&files, &name)
        .into_iter()
        .map(str::to_owned)
        .collect();

    // Before the syntax check, which only says that a name is undefined.
    if !used.is_empty() {
        return Err(PlanFailure::Used(used));
    }

    let flake = FileChange::new(exec, FLAKE_FILE.to_owned(), before, after)?;
    let alone = ChangeSet::new(vec![flake], Affects::Anything);

    Ok(InputPlan {
        name,
        changes: match generated {
            Some(handover) => alone.with_generated(handover),
            None => alone,
        },
        after: After::Drop,
        refusal: None,
    })
}

/// How the generated files change without the modules of the input. `None` when they import none.
fn without_modules(
    hub: &Hub,
    nix: &Nix,
    dir: &Path,
    input: &str,
) -> Result<Option<Handover>, FileError> {
    let session = hub.session();
    let before = load(session, &session.managed_file()?)?;
    let mut after = before.clone();
    after.flake_modules.retain(|module| module.input() != input);

    if after == before {
        return Ok(None);
    }

    let handover = Handover::plan(session, nix, dir, (before, after))?;

    for change in handover.files() {
        if Path::new(&change.file).is_absolute() {
            return Err(FileError::Outside(change.file.clone()));
        }

        // A new or a removed file, which only a save writes.
        if change.before.is_empty() || change.after.is_empty() {
            return Err(FileError::NewLayout);
        }
    }

    Ok(Some(handover))
}

fn read(dir: &Path, file: &str) -> Result<String, PlanFailure> {
    std::fs::read_to_string(dir.join(file)).map_err(|error| {
        log::warn!("cannot read {file}: {error}");
        CheckupError::NothingToFix(file.to_owned()).into()
    })
}

#[cfg(test)]
mod tests;
