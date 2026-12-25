//! A value that was typed for an option, written to a file of the user.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_edit::{Around, EditError, insert, name_in, overwrite, uses};
use drakeflake_exec::CancelToken;
use drakeflake_file::ManagedOptionExt as _;
use drakeflake_flake::Nix;
use drakeflake_plan::{InputMode, ManagedOption, ManagedState, Priority};
use drakeflake_render::OptionName;
use drakeflake_validate::{OptionType, parse_input};

use super::super::Hub;
use super::super::checkup::CheckupMsg;
use super::super::session::Session;
use super::error::OwnFileError;
use super::hosts::Imports;
use super::moving::{Fit, MoveTarget, is_single, listed, load, own_text, value_for};
use super::place::{input_in, inside, sets_by_full_name};
use super::plan::{Edited, check_type, file_change, one_setting, target_of};
use super::verdict::Expected;
use super::{OwnFilesMsg, OwnPlan, flake_folder, shown_name};

pub const MERGED: &str = "Other files add to this value, and the whole value would repeat them. Use “Change in This File…” in a file that sets it.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    pub name: OptionName,
    pub option: ManagedOption,
    /// Where the option is set, with the modules of Home Manager that the system does not list.
    pub files: Vec<PathBuf>,
    /// The value of all files together, for an option that merges them.
    pub merged: Option<String>,
}

impl Placement {
    /// The files that set the option come first.
    fn places(
        &self,
        session: &Session,
        dir: &Path,
        imports: &Imports,
    ) -> Result<Vec<Fit>, OwnFileError> {
        let entry = session.managed_file()?;
        check_unmanaged(session, &load(session, &entry)?, &self.name)?;

        let set_in: Vec<String> = self
            .files
            .iter()
            .map(|file| {
                inside(dir, file).map_or_else(|_| shown_name(dir, file), |inside| inside.name)
            })
            .collect();

        let mut names = imports.own_files();
        names.extend_from_slice(&set_in);
        names.sort();
        names.dedup();

        let (setting, others): (Vec<_>, Vec<_>) = names
            .into_iter()
            .filter_map(|file| Some((own_text(dir, &file)?, file)))
            .partition(|(text, file)| {
                set_in.contains(file)
                    || text
                        .as_ref()
                        .is_ok_and(|text| sets_by_full_name(text, &self.name))
            });

        let taken = setting
            .first()
            .filter(|_| is_single(&self.option))
            .map(|(_, file)| file.clone());

        let value = |file: &str| value_for((&self.name, &self.option), &entry, dir, file);

        let replaced = setting.into_iter().map(|(text, file)| {
            let edited = text.and_then(|text| {
                self.check_merged(Some(&text))?;
                self.replaced(text, &value(&file)?)
            });

            (file, edited)
        });

        let added = others.into_iter().map(|(text, file)| {
            let edited = text.and_then(|before| {
                if let Some(other) = &taken {
                    return Err(OwnFileError::TakesOneValue(other.clone()));
                }

                self.check_merged(None)?;

                Ok(Edited {
                    after: insert(&before, &self.name, &value(&file)?)?,
                    before,
                })
            });

            (file, edited)
        });

        Ok(replaced.chain(added).collect())
    }

    /// The editor starts with the merged value. A file must not get what other files add to it.
    fn check_merged(&self, text: Option<&str>) -> Result<(), OwnFileError> {
        let hides_others = matches!(
            self.option.priority,
            Some(Priority::Force | Priority::Replace | Priority::Override)
        );

        let Some(merged) = self
            .merged
            .as_ref()
            .filter(|_| !hides_others && self.option.mode == InputMode::Typed)
        else {
            return Ok(());
        };

        let own = text
            .map(|text| input_in(text, &self.name, &self.option.type_name))
            .transpose()?
            .unwrap_or_default();

        if own == *merged {
            Ok(())
        } else {
            Err(OwnFileError::other(MERGED))
        }
    }

    fn replaced(&self, before: String, value: &str) -> Result<Edited, OwnFileError> {
        let own_name = name_in(&before, &self.name).ok_or(EditError::NotFound)?;

        if own_name != self.name && uses(value, "config") {
            return Err(EditError::OtherConfig.into());
        }

        let around = if self.option.priority.is_none() && self.option.host.is_none() {
            Around::Kept
        } else {
            Around::Replaced
        };

        Ok(Edited {
            after: overwrite(&before, &own_name, value, around)?,
            before,
        })
    }

    fn expected(&self) -> Result<Expected, OwnFileError> {
        let ty = OptionType::from(self.option.type_name.as_str());

        Ok(match self.option.mode {
            InputMode::Typed => Expected::written(
                &parse_input(&ty, &self.option.input).map_err(OwnFileError::other)?,
                ty.merges(),
            ),
            InputMode::Expression => Expected::AnyValue,
        })
    }
}

/// A setting is either in the generated file or in one of the user.
pub fn check_unmanaged(
    session: &Session,
    managed: &ManagedState,
    name: &OptionName,
) -> Result<(), OwnFileError> {
    let is_in = |state: &ManagedState| state.options.contains_key(name);

    if is_in(managed) {
        Err(OwnFileError::Managed)
    } else if is_in(&session.staged_plan()) {
        Err(OwnFileError::Unsaved)
    } else if managed.specialisations.values().any(is_in) {
        Err(OwnFileError::InSpecialisation)
    } else {
        Ok(())
    }
}

pub fn list(hub: &Arc<Hub>, placement: Placement) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("own-file-targets", move |hub, nix| {
        let result = targets(hub, nix, &placement)
            .inspect_err(|error| log::info!("{} goes into no file: {error}", placement.name));

        hub.post_about_target(epoch, |mail| {
            mail.checkup.post(CheckupMsg::Own(OwnFilesMsg::Targets {
                option: placement.name,
                result,
            }));
        });
    })
}

pub fn targets(
    hub: &Hub,
    nix: &Nix,
    placement: &Placement,
) -> Result<Vec<MoveTarget>, OwnFileError> {
    let target = target_of(hub)?;
    let dir = flake_folder(hub)?;
    let imports = Imports::read(hub, nix, &target, &dir)?;

    placement.places(hub.session(), &dir, &imports).map(listed)
}

pub fn plan(
    hub: &Hub,
    nix: &Nix,
    placement: &Placement,
    file: &str,
) -> Result<OwnPlan, OwnFileError> {
    let target = target_of(hub)?;
    let dir = flake_folder(hub)?;
    let imports = Imports::read(hub, nix, &target, &dir)?;
    let name = &placement.name;

    let edited = placement
        .places(hub.session(), &dir, &imports)?
        .into_iter()
        .find_map(|(each, edited)| (each == file).then_some(edited))
        .ok_or_else(|| OwnFileError::NotImported(file.to_owned()))??;

    let own = file_change(nix.context(), file.to_owned(), edited.before, edited.after)?;
    let source = placement
        .option
        .check_source()
        .map_err(OwnFileError::other)?;

    let unchecked = check_type(nix, &target, name, &source)?;

    let expected = match &unchecked {
        None => placement.expected()?,
        Some(_) => Expected::WasBroken,
    };

    Ok(one_setting(
        name,
        own,
        &imports,
        (expected, unchecked.into_iter().collect()),
    ))
}
