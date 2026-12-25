use std::io::ErrorKind;
use std::path::Path;

use drakeflake_flake::Nix;
use drakeflake_state::ManagedState;

use super::super::HubError;
use super::super::apply::render_plan;
use super::super::error::state_failure;
use super::super::session::Session;
use super::super::setup::relative_to;
use super::{FileChange, FileError, shown_name};

/// The settings that DrakeFlake manages, before and after the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handover {
    pub(super) before: ManagedState,
    pub(super) after: ManagedState,
    pub(super) files: Vec<FileChange>,
}

impl Handover {
    pub fn plan(
        session: &Session,
        nix: &Nix,
        dir: &Path,
        (before, after): (ManagedState, ManagedState),
    ) -> Result<Self, FileError> {
        Ok(Self {
            files: generated_changes(session, nix, dir, &after)?,
            before,
            after,
        })
    }

    #[cfg(test)]
    pub fn of(files: Vec<FileChange>) -> Self {
        Self {
            before: ManagedState::default(),
            after: ManagedState::default(),
            files,
        }
    }

    pub fn files(&self) -> &[FileChange] {
        &self.files
    }

    pub(super) fn reversed(self) -> Self {
        Self {
            before: self.after,
            after: self.before,
            files: self.files.into_iter().map(FileChange::reversed).collect(),
        }
    }

    /// The generated files would be written anew, so an edit since the review would be lost.
    pub(super) fn check_unedited(
        &self,
        session: &Session,
        nix: &Nix,
        dir: &Path,
    ) -> Result<(), FileError> {
        let now = generated_changes(session, nix, dir, &self.after)?;
        let texts = |change: &FileChange| (change.before.clone(), change.after.clone());

        let same = load(session, &session.managed_file()?)? == self.before
            && now.iter().map(texts).eq(self.files.iter().map(texts));

        if same {
            Ok(())
        } else {
            Err(FileError::Changed)
        }
    }
}

pub fn load(session: &Session, entry: &Path) -> Result<ManagedState, FileError> {
    session
        .load_managed(entry)
        .map_err(|error| HubError::invalid(state_failure(&error)).into())
}

/// How the generated files change when they hold `state`.
fn generated_changes(
    session: &Session,
    nix: &Nix,
    dir: &Path,
    state: &ManagedState,
) -> Result<Vec<FileChange>, FileError> {
    let (entry, rendered) = render_plan(session, state).map_err(FileError::other)?;

    // Its file would go too, which this page does not show.
    if drakeflake_file::superseded(&entry, &session.saved_entries())
        .map_err(FileError::other)?
        .is_some()
    {
        return Err(FileError::NewLayout);
    }

    let text = |path: &Path| match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(source) => Err(FileError::Missing {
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
    .map_err(FileError::other)?;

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

            Some(FileChange::unchecked(
                nix.context(),
                name(&path),
                before,
                after,
            ))
        })
        .collect()
}
