//! What every plan needs. The evaluation is asked once who imports which file.

use std::path::Path;

use drakeflake_flake::{Nix, Target, TypeCheck, check_value};
use drakeflake_render::{NixValue, OptionName, render_value};
use drakeflake_state::ManagedState;
use drakeflake_validate::OptionType;

use super::super::changeset::{
    Affects, ChangeSet, Check, Expected, FileChange, Handover, flake_folder, load, unchanged,
};
use super::super::session::Session;
use super::super::{Hub, HubError};
use super::error::OwnFileError;
use super::files::{Files, OwnFile};
use super::{OwnOption, OwnPlan};

pub struct Edited {
    pub file: OwnFile,
    pub after: String,
}

pub struct Planning<'a> {
    pub hub: &'a Hub,
    pub nix: &'a Nix,
    pub target: Target,
    pub files: Files,
}

impl<'a> Planning<'a> {
    pub fn start(hub: &'a Hub, nix: &'a Nix) -> Result<Self, OwnFileError> {
        let target = hub.target().ok_or(HubError::NoTarget)?;

        Ok(Self {
            files: Files::read(hub, nix, &target, flake_folder(hub)?)?,
            hub,
            nix,
            target,
        })
    }

    pub const fn session(&self) -> &'a Session {
        self.hub.session()
    }

    pub fn dir(&self) -> &Path {
        self.files.dir()
    }

    /// The settings that DrakeFlake has written.
    pub fn managed(&self) -> Result<ManagedState, OwnFileError> {
        Ok(load(self.session(), &self.session().managed_file()?)?)
    }

    pub fn change(&self, edited: Edited) -> Result<FileChange, OwnFileError> {
        let Edited { file, after } = edited;
        Ok(FileChange::new(
            self.nix.context(),
            file.name,
            file.text,
            after,
        )?)
    }

    pub fn plan(&self, changes: ChangeSet, notes: Vec<String>) -> OwnPlan {
        OwnPlan {
            hosts: changes
                .own()
                .iter()
                .map(|change| self.files.hosts_of(&change.file))
                .collect(),
            changes,
            notes,
        }
    }

    pub fn one_setting(
        &self,
        option: &OptionName,
        edited: Edited,
        (expected, notes): (Expected, Vec<String>),
    ) -> Result<OwnPlan, OwnFileError> {
        let affected = Affects::Options(vec![option.clone()]);

        let checks = vec![Check {
            option: option.clone(),
            expected,
        }];

        let changes = ChangeSet::new(vec![self.change(edited)?], affected).checked(checks);
        Ok(self.plan(changes, notes))
    }

    /// The setting of `option` goes to the other side, and its value stays.
    pub fn move_setting(
        &self,
        option: &OptionName,
        edited: Edited,
        states: (ManagedState, ManagedState),
        notes: Vec<String>,
    ) -> Result<OwnPlan, OwnFileError> {
        let own = self.change(edited)?;
        let handover = Handover::plan(self.session(), self.nix, self.dir(), states)?;

        let changes = ChangeSet::new(vec![own], Affects::Options(vec![option.clone()]))
            .checked(self.unchanged(vec![option.clone()]))
            .moving(handover);

        Ok(self.plan(changes, notes))
    }

    pub fn unchanged(&self, options: Vec<OptionName>) -> Vec<Check> {
        unchanged(self.nix, &self.target, options)
    }

    pub fn checked(
        &self,
        option: &OwnOption,
        value: &NixValue,
    ) -> Result<(Expected, Option<String>), OwnFileError> {
        let merges = OptionType::from(option.type_name.as_str()).merges();
        let note = self.check_type(&option.name, &render_value(value))?;

        let expected = if note.is_none() {
            Expected::written(value, merges)
        } else {
            Expected::WasBroken
        };

        Ok((expected, note))
    }

    /// Not an error when the check itself could not run, but a note.
    pub fn check_type(
        &self,
        option: &OptionName,
        source: &str,
    ) -> Result<Option<String>, OwnFileError> {
        match check_value(self.nix, &self.target, option, source) {
            Ok(TypeCheck::Valid | TypeCheck::Unknown) => Ok(None),
            Ok(TypeCheck::Invalid(wanted)) => Err(OwnFileError::WrongType(wanted)),
            Ok(TypeCheck::Failed(reason)) => Err(OwnFileError::CheckFailed(reason)),
            Err(error) if error.is_cancelled() => Err(error.into()),
            Err(error) => Ok(Some(format!("The value was not checked: {error}"))),
        }
    }
}
