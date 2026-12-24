//! The source scan misses a file that `flake.nix` lists in `modules`, or that a loader finds by itself.
//! Nix has the last word, but takes seconds.

use std::path::Path;

use drakeflake_flake::{Nix, Target};

use super::console::Console;
use super::load::Loader;
use super::services::Services;
use super::session::Session;
use super::setup::{ImportCheck, evaluate_import, relative_to};
use super::{LoadGeneration, target};

impl Loader<'_> {
    /// Always complete, since the import is no part of the cached data.
    pub fn confirm_import(&self) -> bool {
        let services = Services {
            session: self.session,
            console: self.console,
            mail: self.mail,
            caches: self.caches,
        };

        confirm(services, self.nix, self.generation, self.target);
        true
    }
}

pub fn known(session: &Session, dir: &Path, entry: &Path) -> bool {
    drakeflake_file::is_imported(dir, entry)
        || session.read(|state| state.evaluated_import.as_deref() == Some(entry))
}

pub fn ask_nix(console: &Console, nix: &Nix, target: &Target, entry: &Path) -> ImportCheck {
    let relative = target
        .local_dir()
        .and_then(|dir| dir.canonicalize().ok())
        .and_then(|dir| {
            Some(drakeflake_flake::source_prefix(&dir).join(relative_to(entry, &dir)?))
        });

    let Some(relative) = relative else {
        return ImportCheck::Missing;
    };

    let _activity = console.activity(
        "import-check",
        "Checking that your configuration imports the generated file…".to_owned(),
    );

    evaluate_import(nix, target, &relative)
}

/// Takes back the warning about a missing import when Nix finds the file.
pub fn confirm(services: Services<'_>, nix: &Nix, generation: LoadGeneration, target: &Target) {
    let (Some(dir), Ok(entry)) = (target.local_dir(), services.session.managed_file()) else {
        return;
    };

    // A file that does not exist yet cannot be evaluated.
    if !entry.exists()
        || !drakeflake_file::is_inside(&dir, &entry)
        || drakeflake_file::is_imported(&dir, &entry)
    {
        return;
    }

    let found = match ask_nix(services.console, nix, target, &entry) {
        ImportCheck::Imported => Some(entry),
        ImportCheck::Missing => None,
        ImportCheck::Failed(_) => return,
    };

    let before = services
        .session
        .read(|state| state.evaluated_import.clone());

    if before != found && services.session.set_evaluated_import(generation, found) {
        target::check(services, nix, generation, target);
    }
}

#[cfg(test)]
mod tests;
