use std::borrow::Cow;
use std::path::{Component, Path, PathBuf};

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_edit::{ImportedBy, Module};
use drakeflake_file::{ManagedOptionExt as _, own_value};
use drakeflake_flake::Nix;
use drakeflake_render::OptionName;
use drakeflake_state::{ManagedOption, ManagedState};
use drakeflake_validate::{OptionType, ValueShape, relative_path};
use serde::Serialize;

use super::super::apply::render_plan;
use super::super::checkup::FileChange;
use super::super::error::state_failure;
use super::super::session::Session;
use super::super::setup::relative_to;
use super::super::{Hub, HubError};
use super::error::OwnFileError;
use super::hosts::Imports;
use super::place::inside;
use super::plan::{Edited, file_change, target_of};
use super::verdict::unchanged;
use super::{Handover, OwnPlan, flake_folder, shown_name};

/// A file of the flake that the host imports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MoveTarget {
    /// Relative to the flake folder.
    pub file: String,
    /// Empty when the setting fits in.
    pub refusal: String,
}

pub type Fit = (String, Result<Edited, OwnFileError>);

struct Setting<'a> {
    name: &'a OptionName,
    option: ManagedOption,
    managed: ManagedState,
    entry: PathBuf,
}

impl<'a> Setting<'a> {
    fn read(session: &Session, name: &'a OptionName) -> Result<Self, OwnFileError> {
        let entry = session.managed_file()?;
        let managed = load(session, &entry)?;
        let option = managed
            .options
            .get(name)
            .cloned()
            .ok_or(OwnFileError::NotManaged)?;

        if session.staged_plan().options.get(name) != Some(&option) {
            return Err(OwnFileError::Unsaved);
        }

        // Its definition is written for a base that the generated file holds.
        let specialised = managed
            .specialisations
            .values()
            .any(|inner| inner.options.contains_key(name));

        if specialised {
            return Err(OwnFileError::InSpecialisation);
        }

        Ok(Self {
            name,
            option,
            managed,
            entry,
        })
    }

    /// The texts of the files that can take the setting, with the reason why one cannot.
    fn places(&self, dir: &Path, imports: &Imports) -> Result<Vec<Fit>, OwnFileError> {
        let single = is_single(&self.option);
        let mut places = Vec::new();

        for name in imports.own_files() {
            let text = match own_text(dir, &name) {
                None => continue,
                Some(Ok(text)) => text,
                Some(Err(error)) => {
                    places.push((name, Err(error)));
                    continue;
                }
            };

            if single && Module::new(&text, ImportedBy::System).sets(self.name) {
                return Err(OwnFileError::SetElsewhere(name));
            }

            let moved =
                value_for((self.name, &self.option), &self.entry, dir, &name).and_then(|value| {
                    Ok(Edited {
                        after: Module::new(&text, ImportedBy::System).insert(self.name, &value)?,
                        before: text,
                    })
                });

            places.push((name, moved));
        }

        Ok(places)
    }
}

pub fn is_single(option: &ManagedOption) -> bool {
    option.shape() == ValueShape::Scalar && !OptionType::from(option.type_name.as_str()).merges()
}

/// `None` for a file that is not offered.
pub fn own_text(dir: &Path, name: &str) -> Option<Result<String, OwnFileError>> {
    // It holds modules at most in the arguments of a function.
    if name == FLAKE_FILE {
        return None;
    }

    match inside(dir, Path::new(name)).and_then(|file| file.read_own()) {
        Err(OwnFileError::Generated(_)) => None,
        text => Some(text),
    }
}

/// The value for `file`, where a relative path leads to the same place as from `entry`.
pub fn value_for(
    (name, option): (&OptionName, &ManagedOption),
    entry: &Path,
    dir: &Path,
    file: &str,
) -> Result<String, OwnFileError> {
    let option = with_paths_for(option, dir, (entry, Path::new(file)))?;
    own_value(&option, name.as_str()).map_err(OwnFileError::other)
}

/// The option for a file that stands at `to` instead of `from`.
pub fn with_paths_for<'a>(
    option: &'a ManagedOption,
    dir: &Path,
    (from, to): (&Path, &Path),
) -> Result<Cow<'a, ManagedOption>, OwnFileError> {
    // Any other folder than this one changes the text when there is such a path.
    if let Cow::Borrowed(same) = option.with_paths_from("../") {
        return Ok(Cow::Borrowed(same));
    }

    let folder = |path: &Path| {
        let inside = if path.is_absolute() {
            relative_to(path, dir)?
        } else {
            path.to_path_buf()
        };

        inside.parent().map(Path::to_path_buf)
    };

    let way = folder(to)
        .zip(folder(from))
        .and_then(|(to, from)| leading(&to, &from))
        .ok_or(OwnFileError::RelativePath)?;

    Ok(option.with_paths_from(&way))
}

/// The way between two folders, unless a path in Nix cannot hold it.
pub(super) fn leading(from: &Path, to: &Path) -> Option<String> {
    let mut up = from.components().peekable();
    let mut down = to.components().peekable();

    while up.peek().is_some() && up.peek() == down.peek() {
        up.next();
        down.next();
    }

    let mut way = "../".repeat(up.count());

    if way.is_empty() && down.peek().is_some() {
        way.push_str("./");
    }

    for part in down {
        let Component::Normal(name) = part else {
            return None;
        };

        way.push_str(name.to_str()?);
        way.push('/');
    }

    (way.is_empty() || relative_path(&format!("{way}a")).is_some()).then_some(way)
}

pub fn load(session: &Session, entry: &Path) -> Result<ManagedState, OwnFileError> {
    session
        .load_managed(entry)
        .map_err(|error| HubError::invalid(state_failure(&error)).into())
}

pub fn targets(hub: &Hub, nix: &Nix, name: &OptionName) -> Result<Vec<MoveTarget>, OwnFileError> {
    let target = target_of(hub)?;
    let dir = flake_folder(hub)?;
    let setting = Setting::read(hub.session(), name)?;
    let imports = Imports::read(hub, nix, &target, &dir)?;

    let mut targets = listed(setting.places(&dir, &imports)?);
    targets.sort_by_key(|each| !each.refusal.is_empty());
    Ok(targets)
}

pub fn listed(places: Vec<Fit>) -> Vec<MoveTarget> {
    places
        .into_iter()
        .map(|(file, moved)| MoveTarget {
            file,
            refusal: moved
                .err()
                .map(|error| error.to_string())
                .unwrap_or_default(),
        })
        .collect()
}

pub fn plan(hub: &Hub, nix: &Nix, name: &OptionName, file: &str) -> Result<OwnPlan, OwnFileError> {
    let target = target_of(hub)?;
    let dir = flake_folder(hub)?;
    let setting = Setting::read(hub.session(), name)?;
    let imports = Imports::read(hub, nix, &target, &dir)?;

    let moved = setting
        .places(&dir, &imports)?
        .into_iter()
        .find_map(|(each, moved)| (each == file).then_some(moved))
        .ok_or_else(|| OwnFileError::NotImported(file.to_owned()))??;

    let mut after = setting.managed.clone();
    after.options.remove(name);

    let own = file_change(nix.context(), file.to_owned(), moved.before, moved.after)?;

    Ok(OwnPlan {
        own: vec![own],
        hosts: vec![imports.of(file)],
        handover: Some(Handover {
            generated: generated_changes(hub.session(), nix, &dir, &after)?,
            before: setting.managed,
            after,
        }),
        notes: Vec::new(),
        checks: unchanged(nix, &target, vec![name.clone()]),
        touched: vec![name.clone()],
    })
}

/// How the generated files change when they hold `state`.
pub fn generated_changes(
    session: &Session,
    nix: &Nix,
    dir: &Path,
    state: &ManagedState,
) -> Result<Vec<FileChange>, OwnFileError> {
    let (entry, rendered) = render_plan(session, state).map_err(OwnFileError::other)?;

    // Its file would go too, which this page does not show.
    if drakeflake_file::superseded(&entry, &session.saved_entries())
        .map_err(OwnFileError::other)?
        .is_some()
    {
        return Err(OwnFileError::NewLayout);
    }

    let text = |path: &Path| match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(source) => Err(OwnFileError::Missing {
            file: shown_name(dir, path),
            source,
        }),
    };

    let previous = text(&entry)?;
    let real = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());

    let name = |path: &Path| {
        relative_to(path, &real)
            .map_or_else(|| shown_name(dir, path), |file| file.display().to_string())
    };

    let plan = drakeflake_file::write_plan(
        &entry,
        rendered,
        (!previous.is_empty()).then_some(previous.as_str()),
        drakeflake_file::settings_folder(&entry)
            .as_deref()
            .map(Path::new),
    )
    .map_err(OwnFileError::other)?;

    let removed = plan.remove.into_iter().map(|path| (path, String::new()));

    plan.write
        .into_iter()
        .chain(removed)
        .filter_map(|(path, after)| {
            let before = match text(&path) {
                Ok(before) if before == after => return None,
                Ok(before) => before,
                Err(error) => return Some(Err(error)),
            };

            let change = drakeflake_checkup::diff(nix.context(), &before, &after)
                .map_err(OwnFileError::from)
                .map(|diff| FileChange {
                    file: name(&path),
                    before,
                    after,
                    diff,
                });

            Some(change)
        })
        .collect()
}
