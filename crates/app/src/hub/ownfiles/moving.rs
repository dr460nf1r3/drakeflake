use std::borrow::Cow;
use std::path::{Component, Path, PathBuf};

use drakeflake_file::{ManagedOptionExt as _, own_value};
use drakeflake_flake::Nix;
use drakeflake_render::OptionName;
use drakeflake_state::{ManagedOption, ManagedState};
use drakeflake_validate::{OptionType, ValueShape, relative_path};
use serde::Serialize;

use super::super::Hub;
use super::super::changeset::load;
use super::super::session::Session;
use super::super::setup::relative_to;
use super::OwnPlan;
use super::error::{OwnFileError, refusal};
use super::files::Files;
use super::planning::{Edited, Planning};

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

    /// The files that can take the setting, with the reason why one cannot.
    fn places(&self, files: &Files) -> Result<Vec<Fit>, OwnFileError> {
        let single = is_single(&self.option);
        let mut places = Vec::new();

        for each in files.takers() {
            if single && each.may_set(self.name) {
                return Err(OwnFileError::SetElsewhere(each.file.name.clone()));
            }

            let moved = each.own().and_then(|file| {
                let setting = (self.name, &self.option);
                let value = value_for(setting, &self.entry, files.dir(), &file.name)?;

                Ok(Edited {
                    after: file.module().insert(self.name, &value)?,
                    file: file.clone(),
                })
            });

            places.push((each.file.name.clone(), moved));
        }

        Ok(places)
    }
}

pub fn is_single(option: &ManagedOption) -> bool {
    option.shape() == ValueShape::Scalar && !OptionType::from(option.type_name.as_str()).merges()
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

pub fn targets(hub: &Hub, nix: &Nix, name: &OptionName) -> Result<Vec<MoveTarget>, OwnFileError> {
    let setting = Setting::read(hub.session(), name)?;
    let files = Planning::start(hub, nix)?.files;

    let mut targets = listed(setting.places(&files)?);
    targets.sort_by_key(|each| !each.refusal.is_empty());
    Ok(targets)
}

pub fn listed(places: Vec<Fit>) -> Vec<MoveTarget> {
    places
        .into_iter()
        .map(|(file, moved)| MoveTarget {
            file,
            refusal: refusal(moved),
        })
        .collect()
}

/// What happens to `file` among `places`.
pub fn chosen(places: Vec<Fit>, file: &str) -> Result<Edited, OwnFileError> {
    places
        .into_iter()
        .find_map(|(each, edited)| (each == file).then_some(edited))
        .ok_or_else(|| OwnFileError::NotImported(file.to_owned()))?
}

pub fn plan(hub: &Hub, nix: &Nix, name: &OptionName, file: &str) -> Result<OwnPlan, OwnFileError> {
    let setting = Setting::read(hub.session(), name)?;
    let planning = Planning::start(hub, nix)?;
    let moved = chosen(setting.places(&planning.files)?, file)?;

    let mut after = setting.managed.clone();
    after.options.remove(name);

    planning.move_setting(name, moved, (setting.managed, after), Vec::new())
}
