//! Which settings are behind a unit.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::{FlakeError, Target};
use drakeflake_render::OptionName;
use drakeflake_store::OptionIndex;
use serde::Serialize;
use serde_json::Value;

use super::{Definition, Definitions, UnitKey, UnitsMsg};
use crate::hub::editor::{Location, locate};
use crate::hub::job::Job;
use crate::hub::values::evaluate_values;
use crate::hub::{Hub, NIX_STORE, Ticket};

const ENABLE: &str = ".enable";
const MODULES: &str = "modules/";

/// One module can declare hundreds of options.
const MAX_SETTINGS: usize = 12;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Origin {
    pub source: Source,
    /// The one that defines the unit itself.
    pub option: String,
    /// The option that has `option` as an entry.
    pub parent: String,
    /// The package that brings the unit.
    pub package: String,
    /// Only those in files of the user.
    pub places: Vec<Location>,
    pub settings: Vec<Setting>,
    /// How many options of the same module are not in `settings`.
    pub more: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Configuration,
    Systemd,
    Package,
    /// Such as a unit made by hand or by a generator.
    #[default]
    Elsewhere,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Setting {
    pub name: OptionName,
    /// `None` for an option that turns nothing on, and for one without a known value.
    pub on: Option<bool>,
}

impl Origin {
    fn of_file(fragment: Option<&Path>) -> Self {
        let Some(package) = fragment.and_then(package_of) else {
            return Self::default();
        };

        if package.starts_with("systemd-") {
            return Self {
                source: Source::Systemd,
                ..Self::default()
            };
        }

        Self {
            source: Source::Package,
            package,
            ..Self::default()
        }
    }
}

pub fn find_origin(
    hub: &Arc<Hub>,
    key: UnitKey,
    definitions: Arc<Definitions>,
    fragment: Option<PathBuf>,
) -> Ticket {
    hub.ask_about_target(
        "unit origin",
        move |job, target| {
            let found = definitions.behind(&key);

            Ok::<_, FlakeError>(found.first().map_or_else(
                || Origin::of_file(fragment.as_deref()),
                |first| defined(job, target, first, &found),
            ))
        },
        |mail, reply| mail.units.post(UnitsMsg::Origin(reply)),
    )
}

fn defined(job: &Job, target: &Target, first: &Definition, all: &[&Definition]) -> Origin {
    let option = first.option();
    let dir = target.local_dir();
    let (mut places, mut modules) = (Vec::new(), Vec::new());

    for file in all.iter().map(|one| &one.found.file) {
        let place = locate(&option, core::slice::from_ref(file), dir.as_deref())
            .pop()
            .filter(|place| place.local);

        match place {
            Some(place) if places.contains(&place) => {}
            Some(place) => places.push(place),
            None => modules.push(file.as_str()),
        }
    }

    let names = (!modules.is_empty())
        .then(|| job.hub.caches().for_target(target).options(&first.tree))
        .flatten()
        .map(|index| options_of(&index, &modules))
        .unwrap_or_default();

    let (settings, more) = settings(names, |switches| {
        evaluate_values(&job.nix, target, switches)
            .into_iter()
            .map(|value| value.as_ref().ok().and_then(Value::as_bool))
            .collect()
    });

    Origin {
        source: Source::Configuration,
        option: option.to_string(),
        parent: first.parent(),
        package: String::new(),
        places,
        settings,
        more,
    }
}

/// The options that the same module files declare are the settings behind the unit.
fn options_of(index: &OptionIndex, modules: &[&str]) -> Vec<OptionName> {
    index
        .iter()
        .filter(|option| !option.templated && !option.read_only)
        .filter(|option| {
            option.declarations.iter().any(|declared| {
                modules
                    .iter()
                    .any(|module| is_same_module(declared, module))
            })
        })
        .map(|option| option.name.clone())
        .collect()
}

/// What is turned on comes first, since that is most likely the setting that brought the unit.
fn settings(
    names: Vec<OptionName>,
    evaluate: impl FnOnce(&[OptionName]) -> Vec<Option<bool>>,
) -> (Vec<Setting>, usize) {
    let total = names.len();
    let (mut switches, others): (Vec<_>, Vec<_>) = names
        .into_iter()
        .partition(|name| name.as_str().ends_with(ENABLE));

    switches.truncate(MAX_SETTINGS);

    let values = if switches.is_empty() {
        Vec::new()
    } else {
        evaluate(&switches)
    };

    let mut found: Vec<Setting> = switches
        .into_iter()
        .zip(values)
        .map(|(name, on)| Setting { name, on })
        .collect();

    found.sort_by_key(|setting| setting.on != Some(true));
    found.extend(others.into_iter().map(|name| Setting { name, on: None }));
    found.truncate(MAX_SETTINGS);

    let more = total - found.len();
    (found, more)
}

/// The index names a file of nixpkgs as `nixos/modules/…` and one of Home Manager as `<home-manager/modules/…>`.
fn is_same_module(declared: &str, file: &str) -> bool {
    let tail = |path: &str| {
        path.split_once(MODULES)
            .map(|(_, tail)| tail.trim_end_matches('>').to_owned())
    };

    declared == file || tail(declared).is_some_and(|name| Some(name) == tail(file))
}

/// `pipewire-1.4.2` for a unit in its store path. NixOS puts what it writes itself into `unit-…`.
fn package_of(fragment: &Path) -> Option<String> {
    let real = fragment.canonicalize().ok()?;
    let inside = real.strip_prefix(NIX_STORE).ok()?;
    let folder = inside.iter().next()?.to_str()?;
    let (_, name) = folder.split_once('-')?;

    (!name.starts_with("unit-")).then(|| name.to_owned())
}

#[cfg(test)]
mod tests;
