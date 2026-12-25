//! A value that was typed for an option, written to a file of the user.

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_edit::{Around, Module};
use drakeflake_exec::CancelToken;
use drakeflake_file::ManagedOptionExt as _;
use drakeflake_flake::Nix;
use drakeflake_render::OptionName;
use drakeflake_state::{InputMode, ManagedOption, ManagedState, Priority};
use drakeflake_validate::{OptionType, parse_input};

use super::super::Hub;
use super::super::changeset::{Expected, FileError, load};
use super::super::session::Session;
use super::error::OwnFileError;
use super::files::{Files, Imported, OwnFile};
use super::moving::{Fit, MoveTarget, chosen, is_single, listed, value_for};
use super::place::input_in;
use super::planning::{Edited, Planning};
use super::typed::repeats_others;
use super::{OwnFilesMsg, OwnPlan};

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
    fn places(&self, session: &Session, files: &Files) -> Result<Vec<Fit>, OwnFileError> {
        let entry = session.managed_file()?;
        check_unmanaged(session, &load(session, &entry)?, &self.name)?;

        let named: Vec<Imported> = self
            .files
            .iter()
            .map(|file| files.named(file))
            .filter(Imported::takes_settings)
            .collect();

        // The modules of a Home Manager user are not among the files of the system.
        let mut all: Vec<&Imported> = named.iter().chain(files.takers()).collect();
        all.sort_by(|first, second| first.file.name.cmp(&second.file.name));
        all.dedup_by(|first, second| first.file.name == second.file.name);

        let (setting, others): (Vec<_>, Vec<_>) = all.into_iter().partition(|each| {
            named.iter().any(|own| own.file.name == each.file.name) || each.may_set(&self.name)
        });

        let taken = setting
            .first()
            .filter(|_| is_single(&self.option))
            .map(|each| each.file.name.clone());

        let value =
            |file: &OwnFile| value_for((&self.name, &self.option), &entry, files.dir(), &file.name);

        let edited = |each: &Imported, edit: &dyn Fn(&OwnFile) -> Result<String, OwnFileError>| {
            let edited = each.own().and_then(|file| {
                Ok(Edited {
                    after: edit(file)?,
                    file: file.clone(),
                })
            });

            (each.file.name.clone(), edited)
        };

        let replaced = setting.iter().map(|each| {
            edited(each, &|file| {
                self.check_merged(Some(file.module()))?;
                self.replaced(file.module(), &value(file)?)
            })
        });

        let added = others.iter().map(|each| {
            edited(each, &|file| {
                if let Some(other) = &taken {
                    return Err(OwnFileError::TakesOneValue(other.clone()));
                }

                self.check_merged(None)?;
                Ok(file.module().insert(&self.name, &value(file)?)?)
            })
        });

        Ok(replaced.chain(added).collect())
    }

    fn check_merged(&self, module: Option<Module<'_>>) -> Result<(), OwnFileError> {
        let hides_others = matches!(
            self.option.priority,
            Some(Priority::Force | Priority::Replace | Priority::Override)
        );

        if hides_others || self.option.mode == InputMode::Expression {
            return Ok(());
        }

        let own = module
            .map(|module| input_in(module, &self.name, &self.option.type_name))
            .transpose()?;

        if repeats_others(self.merged.as_deref(), own.as_deref()) {
            Err(OwnFileError::other(MERGED))
        } else {
            Ok(())
        }
    }

    fn replaced(&self, module: Module<'_>, value: &str) -> Result<String, OwnFileError> {
        let around = if self.option.priority.is_none() && self.option.host.is_none() {
            Around::Kept
        } else {
            Around::Replaced
        };

        Ok(module.overwrite(&self.name, value, around)?)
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
            mail.own_files.post(OwnFilesMsg::Targets {
                option: placement.name,
                result,
            });
        });
    })
}

pub fn targets(
    hub: &Hub,
    nix: &Nix,
    placement: &Placement,
) -> Result<Vec<MoveTarget>, OwnFileError> {
    let files = Planning::start(hub, nix)?.files;
    placement.places(hub.session(), &files).map(listed)
}

pub fn plan(
    hub: &Hub,
    nix: &Nix,
    placement: &Placement,
    file: &str,
) -> Result<OwnPlan, OwnFileError> {
    let planning = Planning::start(hub, nix)?;
    let edited = chosen(placement.places(hub.session(), &planning.files)?, file)?;

    if edited.after == edited.file.text {
        return Err(FileError::SameValue.into());
    }

    let source = placement
        .option
        .check_source()
        .map_err(OwnFileError::other)?;

    let unchecked = planning.check_type(&placement.name, &source)?;

    let expected = match &unchecked {
        None => placement.expected()?,
        Some(_) => Expected::WasBroken,
    };

    planning.one_setting(
        &placement.name,
        edited,
        (expected, unchecked.into_iter().collect()),
    )
}
