use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::{Nix, Target};

use super::apply::render_plan;
use super::error::state_failure;
use super::operations::{Exclusive, Operation, Outcome};
use super::{Hub, HubError, LoadGeneration, SetupMsg, reload};
use crate::hub::load;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportCheck {
    Imported,
    Missing,
    Failed(String),
}

struct Checked {
    target: Target,
    relative: PathBuf,
    entry: PathBuf,
    generation: LoadGeneration,
}

impl Exclusive {
    fn write_for_import_check(&self) -> Result<Checked, ImportCheck> {
        let (target, fingerprint, generation) = self
            .session()
            .read(|state| (state.target.clone(), state.fresh.clone(), state.generation));

        let Some(target) = target else {
            return Err(ImportCheck::Failed(HubError::NoTarget.to_string()));
        };

        let Some(local) = target.local_dir() else {
            return Err(ImportCheck::Failed(HubError::NoLocalFlake.to_string()));
        };

        let flake_dir = local.canonicalize().map_err(|err| {
            ImportCheck::Failed(format!("Cannot open {}: {err}", local.display()))
        })?;

        let path = self
            .session()
            .managed_file()
            .map_err(|error| ImportCheck::Failed(error.to_string()))?;

        let Some(relative) = relative_to(&path, &flake_dir) else {
            return Err(ImportCheck::Failed(format!(
                "{} is not inside the flake folder {}.",
                path.display(),
                flake_dir.display()
            )));
        };

        let state = self
            .session()
            .load_managed(&path)
            .map_err(|error| ImportCheck::Failed(state_failure(&error)))?;

        let keeps_values = fingerprint.as_deref().filter(|fresh| {
            state.is_empty()
                && reload::flake_matches_cache(fresh, self.hub().caches(), self.nix(), &target)
        });

        let (entry, rendered) = render_plan(self.session(), &state)
            .map_err(|errors| ImportCheck::Failed(errors.to_string()))?;

        let Ok(written) = self.save_plan(&entry, rendered) else {
            return Err(ImportCheck::Failed(format!(
                "Could not write {}. See the console.",
                entry.display()
            )));
        };

        self.track_written(&written);

        if let Some(fresh) = keeps_values {
            reload::adopt_fingerprint(
                self.hub().services(),
                generation,
                self.nix(),
                &target,
                fresh,
            );
        }

        Ok(Checked {
            target,
            relative: drakeflake_flake::source_prefix(&flake_dir).join(relative),
            entry,
            generation,
        })
    }
}

pub fn scan_flakes(owner: &Arc<Hub>) {
    owner.spawn_background("flake-scan", |hub, _| {
        let started = std::time::Instant::now();
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let found = drakeflake_flake::find_system_flakes(home.as_deref());

        log::debug!(
            "found {} system flakes in {:.1?}",
            found.len(),
            started.elapsed()
        );
        hub.mail.setup.post(SetupMsg::FlakeCandidates(found));
    });
}

pub fn check_import(owner: &Arc<Hub>) {
    let started = owner.spawn_exclusive(Operation::ImportCheck, |run| {
        match run.write_for_import_check() {
            Ok(checked) => {
                run.hub().spawn_background("import-eval", move |hub, nix| {
                    let import = {
                        let _activity = hub.console().activity(
                            "import-check",
                            "Checking that your configuration imports the generated file…"
                                .to_owned(),
                        );

                        evaluate_import(nix, &checked.target, &checked.relative)
                    };

                    if import == ImportCheck::Imported {
                        hub.session()
                            .set_evaluated_import(checked.generation, Some(checked.entry));
                    }

                    let unread = import == ImportCheck::Imported
                        && hub.session().read(|state| state.fresh.is_none());

                    hub.mail.setup.post(SetupMsg::ImportCheck(import));

                    // The running or failed load read the flake without the file.
                    if unread {
                        load::restart(hub);
                    }
                });
                Outcome::Succeeded
            }
            Err(failed) => {
                run.mail().setup.post(SetupMsg::ImportCheck(failed));
                Outcome::Failed
            }
        }
    });

    if let Err(error) = started {
        owner
            .mail
            .setup
            .post(SetupMsg::ImportCheck(ImportCheck::Failed(
                error.to_string(),
            )));
    }
}

/// `relative` is the path in the store copy, which holds the whole repository.
pub(super) fn evaluate_import(nix: &Nix, target: &Target, relative: &Path) -> ImportCheck {
    match drakeflake_flake::module_arg_files(nix, target) {
        Ok(files) if drakeflake_flake::lists_file(&files, relative) => {
            log::info!(
                "{}#{} imports {}",
                target.flake,
                target.host,
                relative.display()
            );
            ImportCheck::Imported
        }
        Ok(files) => {
            log::info!(
                "{}#{} does not import {} ({} files define _module.args)",
                target.flake,
                target.host,
                relative.display(),
                files.len()
            );
            ImportCheck::Missing
        }
        Err(error) => {
            log::warn!("import check failed: {error}");
            ImportCheck::Failed(error.to_string())
        }
    }
}

pub(super) fn relative_to(path: &Path, dir: &Path) -> Option<PathBuf> {
    let parent = path.parent()?;
    let name = path.file_name()?;

    let real = parent
        .canonicalize()
        .unwrap_or_else(|_| parent.to_path_buf());

    real.strip_prefix(dir)
        .or_else(|_| parent.strip_prefix(dir))
        .ok()
        .map(|inside| inside.join(name))
}

#[must_use = "the line is only built, not written to a file"]
pub fn import_line(entry: &Path, flake_dir: &Path) -> Option<String> {
    let dir = flake_dir.canonicalize().ok()?;
    let relative = relative_to(entry, &dir).or_else(|| relative_to(entry, flake_dir))?;

    let imported = if relative
        .file_name()
        .is_some_and(|name| name == drakeflake_file::FOLDER_ENTRY)
    {
        relative
            .parent()
            .filter(|folder| !folder.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
    } else {
        relative
    };

    Some(format!("imports = [ ./{} ];", imported.display()))
}

#[cfg(test)]
mod tests;
