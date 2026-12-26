//! What a recipe looks at before it can say what it would change.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::{FlakeError, Nix, PackageUser, SystemKind, Target};
use drakeflake_hardware::Facts;
use drakeflake_plan::has_generated_header;
use drakeflake_render::{OptionName, PackageAttr};
use drakeflake_state::ManagedState;
use drakeflake_store::{OptionIndex, PackageIndex, ValueSnapshot};
use serde_json::Value;

use super::fleet::Reload;
use super::job::Job;
use super::package_policy::{self, Problem};
use super::values::evaluate_values;
use super::{EvalError, Hub, OptionsMsg, PackagesMsg, Reply, Ticket, hardware};

#[derive(Debug)]
pub enum RecipesMsg {
    Reset(Reload),
    Index(Arc<OptionIndex>),
    /// Of the selected user of Home Manager. `None` once another one is selected.
    HomeIndex(Option<Arc<OptionIndex>>),
    Snapshot(Arc<ValueSnapshot>),
    HomeSnapshot(Arc<ValueSnapshot>),
    Packages(Arc<PackageIndex>),
    Installed(HashSet<PackageAttr>),
    Users(Vec<PackageUser>),
    /// The generated file or the staged changes are different now. Holds what is saved.
    Changed(Box<ManagedState>),
    Seen(Reply<Seen, EvalError>),
    /// The changes list took a recipe or its removal, or says why not.
    Staged(Result<(), String>),
}

#[derive(Debug, Default)]
pub struct Seen {
    pub values: BTreeMap<OptionName, Value>,
    /// The files of the user that set an option.
    pub files: BTreeMap<OptionName, Vec<String>>,
    /// `None` when the configuration is not the one of this computer.
    pub facts: Option<Box<Facts>>,
    /// The names of the secrets that sops-nix puts on the system.
    pub secrets: Vec<String>,
    pub problems: Vec<Problem>,
}

/// What there is to find out.
#[derive(Debug, Default)]
pub struct Wanted {
    pub options: Vec<OptionName>,
    pub unfree: Vec<PackageAttr>,
    /// A question asks for a secret.
    pub secrets: bool,
    pub snapshots: Vec<Arc<ValueSnapshot>>,
}

impl RecipesMsg {
    pub(super) fn of_options(message: &OptionsMsg) -> Option<Self> {
        if let OptionsMsg::Index(index) = message {
            Some(Self::Index(Arc::clone(index)))
        } else if let OptionsMsg::Snapshot(snapshot) = message {
            Some(Self::Snapshot(Arc::clone(snapshot)))
        } else {
            None
        }
    }

    pub(super) fn of_home(message: &OptionsMsg) -> Option<Self> {
        if let OptionsMsg::Index(index) = message {
            Some(Self::HomeIndex(Some(Arc::clone(index))))
        } else if let OptionsMsg::Snapshot(snapshot) = message {
            Some(Self::HomeSnapshot(Arc::clone(snapshot)))
        } else {
            matches!(
                message,
                OptionsMsg::Reset | OptionsMsg::HomeReset { epoch: _ }
            )
            .then_some(Self::HomeIndex(None))
        }
    }

    pub(super) fn of_packages(message: &PackagesMsg) -> Option<Self> {
        if let PackagesMsg::Index(index) = message {
            Some(Self::Packages(Arc::clone(index)))
        } else if let PackagesMsg::Installed(names) = message {
            Some(Self::Installed(names.clone()))
        } else if let PackagesMsg::Users(users) = message {
            Some(Self::Users(users.clone()))
        } else {
            None
        }
    }
}

pub fn look(hub: &Arc<Hub>, wanted: Wanted) -> Ticket {
    hub.ask_about_target(
        "recipe",
        move |job, target| {
            let _activity = job
                .hub
                .console()
                .activity("recipe", "Reading what is set now…");

            let problems = if wanted.unfree.is_empty() {
                Vec::new()
            } else {
                package_policy::problems_of(&job.nix, target, &wanted.unfree)?
            };

            let results = evaluate_values(&job.nix, target, &wanted.options);
            let mut values = BTreeMap::new();

            for (name, result) in wanted.options.iter().zip(results) {
                match result {
                    Ok(value) => {
                        values.insert(name.clone(), value);
                    }
                    Err(error) if error.is_cancelled() => return Err(error),
                    Err(error) => log::debug!("the value of {name} is unknown: {error}"),
                }
            }

            Ok(Seen {
                secrets: if wanted.secrets {
                    secrets(&job.nix, target)?
                } else {
                    Vec::new()
                },
                values,
                files: files(job, target.local_dir().as_deref(), &wanted),
                facts: hardware::root(target, &job.nix).map(|root| Box::new(Facts::read(&root))),
                problems,
            })
        },
        |mail, reply| mail.recipes.post(RecipesMsg::Seen(reply)),
    )
}

/// Of the configuration itself, since a home has a `config` of its own.
fn secrets(nix: &Nix, target: &Target) -> Result<Vec<String>, FlakeError> {
    let found = drakeflake_flake::secrets(nix, target)?;

    Ok(found
        .secrets
        .into_iter()
        .filter(|secret| secret.user.is_none() || target.kind == SystemKind::Home)
        .map(|secret| secret.name)
        .collect())
}

/// Names as the user knows them, without the generated files.
fn files(
    job: &Job,
    flake_dir: Option<&Path>,
    wanted: &Wanted,
) -> BTreeMap<OptionName, Vec<String>> {
    let mut found: BTreeMap<OptionName, Vec<String>> = BTreeMap::new();

    for snapshot in &wanted.snapshots {
        let locations = job.hub.locate_options(snapshot, flake_dir);

        for name in &wanted.options {
            let files = locations
                .get(name)
                .into_iter()
                .flatten()
                .filter(|location| !is_generated(&location.file))
                .map(|location| location.display.clone());

            found.entry(name.clone()).or_default().extend(files);
        }
    }

    found
}

fn is_generated(file: &PathBuf) -> bool {
    std::fs::read_to_string(file).is_ok_and(|text| has_generated_header(&text))
}
