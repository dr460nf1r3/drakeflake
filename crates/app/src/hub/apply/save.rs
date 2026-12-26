use std::fs;
use std::path::{Path, PathBuf};

use drakeflake_file::{Superseded, WriteMethod};
use drakeflake_git::{FileState, file_state};
use drakeflake_plan::WritePlan;

use super::super::helper_path;
use super::super::operations::{Exclusive, Logged, Outcome};

impl Exclusive {
    pub(in crate::hub) fn save_plan(
        &self,
        path: &Path,
        rendered: drakeflake_file::Rendered,
    ) -> Result<WritePlan, Outcome> {
        let (plan, superseded) = self.plan_save(path, rendered)?;

        let unchanged = plan.remove.is_empty()
            && plan.write.iter().all(|(file, text)| {
                fs::read_to_string(file).ok().as_deref() == Some(text.as_str())
            });

        if unchanged {
            self.console()
                .log(format!("{} is already up to date.", path.display()));

            return Ok(plan);
        }

        // The history of the new entry then starts with the settings of the old one.
        let replaced = match &superseded {
            Some(old) => self.back_up(old, path)?,
            None => None,
        };

        let backup = self.back_up(path, path)?.or(replaced);

        let method =
            drakeflake_file::write_files(self.nix().context(), &plan, helper_path().as_deref())
                .map_err(|error| {
                    if error.is_cancelled() {
                        self.console().log(error.to_string());
                        Outcome::Cancelled
                    } else {
                        self.console().error(error.to_string());
                        Outcome::Failed
                    }
                })?;

        let how = if method == WriteMethod::Elevated {
            " with administrator rights"
        } else {
            ""
        };

        let removed = if plan.remove.is_empty() {
            String::new()
        } else {
            format!(", removed {} no longer used", plan.remove.len())
        };

        let saved = match plan.write.len() {
            1 => "1 file".to_owned(),
            count => format!("{count} files"),
        };

        self.console().log(format!("Saved {saved}{how}{removed}."));

        if superseded.is_some() {
            self.tell_new_import(path);
        }

        if let Some(copy) = backup {
            self.record_backup(copy);
        }

        Ok(plan)
    }

    /// The plan, and the entry of another layout that it removes.
    fn plan_save(
        &self,
        path: &Path,
        rendered: drakeflake_file::Rendered,
    ) -> Result<(WritePlan, Option<PathBuf>), Logged> {
        let previous = fs::read_to_string(path)
            .inspect_err(|err| {
                if err.kind() != std::io::ErrorKind::NotFound {
                    log::warn!("cannot read {}: {err}", path.display());
                }
            })
            .ok();

        let parts = drakeflake_file::settings_folder(path).map(PathBuf::from);
        let mut plan =
            drakeflake_file::write_plan(path, rendered, previous.as_deref(), parts.as_deref())
                .map_err(|error| {
                    self.console().error(format!("Not writing: {error}"));
                    Logged
                })?;

        let saved = self.session().saved_entries();
        let taken = plan
            .write
            .keys()
            .find(|file| *file != path && drakeflake_file::is_among(file, &saved));

        if let Some(file) = taken {
            self.console().error(format!(
                "Not writing: {} is the output file of another target. Choose another output file or layout rule in Settings.",
                file.display()
            ));
            return Err(Logged);
        }

        let superseded = self.replace_superseded(&mut plan, &saved);
        plan.remove
            .retain(|file| !drakeflake_file::is_among(file, &saved));

        Ok((plan, superseded))
    }

    pub(in crate::hub) fn track_written(&self, plan: &WritePlan) {
        for file in plan.write.keys() {
            if file_state(self.nix().context(), file) != FileState::Untracked {
                continue;
            }

            match drakeflake_file::git_track(self.nix().context(), file) {
                Ok(()) => self.console().log(format!(
                    "Marked {} for git (git add --intent-to-add) so the flake can see it",
                    file.display()
                )),
                Err(error) => self.console().warn(format!(
                    "Could not mark {} for git: {error}",
                    file.display()
                )),
            }
        }
    }

    /// Copies `file` into the history of `entry`.
    fn back_up(&self, file: &Path, entry: &Path) -> Result<Option<PathBuf>, Logged> {
        let backup = drakeflake_file::backup_dir_for(entry)
            .map_err(|error| error.to_string())
            .and_then(|dir| {
                drakeflake_file::backup_to(file, &dir).map_err(|error| error.to_string())
            })
            .map_err(|error| {
                self.console()
                    .error(format!("Not writing, backup failed: {error}"));
                Logged
            })?;

        if let Some(saved) = &backup {
            self.console().log(format!(
                "Backed up the previous file to {}",
                saved.display()
            ));
        }

        Ok(backup)
    }

    /// Plans the removal of the entry another layout left in the same folder, and of its parts.
    pub(in crate::hub) fn replace_superseded(
        &self,
        plan: &mut WritePlan,
        saved: &[PathBuf],
    ) -> Option<PathBuf> {
        let Superseded { entry, parts } = drakeflake_file::superseded(&plan.entry, saved)
            .inspect_err(|error| {
                self.console().warn(format!(
                    "Cannot tell whether an old entry file is still imported: {error}"
                ));
            })
            .ok()??;

        // A layout rule can give a part this name.
        if plan.write.contains_key(&entry) || plan.remove.contains(&entry) {
            return None;
        }

        for file in parts.into_iter().chain([entry.clone()]) {
            if !plan.write.contains_key(&file) && !plan.remove.contains(&file) {
                plan.remove.push(file);
            }
        }

        Some(entry)
    }

    fn tell_new_import(&self, entry: &Path) {
        let import = entry
            .file_name()
            .is_some_and(|name| name == drakeflake_file::FOLDER_ENTRY)
            .then(|| entry.parent())
            .flatten()
            .unwrap_or(entry);

        self.console().warn(format!(
            "The settings now start at {}. The old entry file is removed. Change your import to {}.",
            entry.display(),
            import.display()
        ));
    }
}
