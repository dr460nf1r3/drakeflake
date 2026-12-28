use std::path::Path;

use drakeflake_flake::Target;
use drakeflake_plan::WritePlan;
use drakeflake_state::ManagedState;

use super::{Prepared, commit_applied, head_text, read_lock_bytes};
use crate::hub::operations::Exclusive;

/// Commits what an earlier apply saved before its rebuild failed. Never creates a repository.
pub fn commit_saved(run: &Exclusive, target: &Target) {
    if run.session().auto_commit()
        && let Some(dir) = target.local_dir()
        && let Ok(entry) = run.session().managed_file()
    {
        commit_entry(run, &dir, &entry);
    }
}

pub(super) fn commit_entry(run: &Exclusive, dir: &Path, entry: &Path) {
    let context = run.nix().context();

    if drakeflake_git::Repository::at(context, dir)
        .check()
        .is_err()
    {
        return;
    }

    let Ok(state) = run.session().load_managed(entry) else {
        return;
    };

    let committed = head_text(context, dir, entry)
        .and_then(|text| ManagedState::parse(&text).ok())
        .flatten();

    let text = std::fs::read_to_string(entry).unwrap_or_default();
    let parts = drakeflake_file::listed_parts(entry, &text).unwrap_or_default();
    let written = WritePlan {
        entry: entry.to_path_buf(),
        write: parts
            .into_iter()
            .chain([entry.to_path_buf()])
            .filter(|file| file.is_file())
            .map(|file| (file, String::new()))
            .collect(),
        ..WritePlan::default()
    };

    let prepared = Prepared {
        dir: Some(dir.to_path_buf()),
        created_repository: false,
        lock: read_lock_bytes(&dir.join("flake.lock")),
    };

    commit_applied(run, &prepared, &written, committed.as_ref(), &state);
}
