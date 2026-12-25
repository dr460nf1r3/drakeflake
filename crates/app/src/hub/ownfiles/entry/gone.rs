use std::path::Path;

use drakeflake_flake::{Entries, FlakeError, Nix, Target};
use drakeflake_render::OptionName;

use super::super::super::editor::local_copy;
use super::super::shown_name;
use super::super::verdict::Verdict;
use super::split;

/// Asks for the list of entries, since a removed entry has no value to compare.
pub fn verify_gone(nix: &Nix, target: &Target, entry: &OptionName) -> Verdict {
    let (parent, label) = split(entry);

    match drakeflake_flake::entries(nix, target, &parent) {
        Ok(found) => remaining(&found, &label, target.local_dir().as_deref()).map_or(
            Verdict::AsWanted,
            |files| Verdict::Remains {
                option: entry.clone(),
                files,
            },
        ),
        Err(error) => failed(parent, &error),
    }
}

fn failed(option: OptionName, error: &FlakeError) -> Verdict {
    if error.is_cancelled() {
        Verdict::Unknown(error.to_string())
    } else {
        Verdict::Broken {
            option,
            error: error.to_string(),
        }
    }
}

/// The files that still set the entry. Without one, a module of NixOS does.
fn remaining(found: &Entries, label: &str, dir: Option<&Path>) -> Option<String> {
    let mut files: Vec<String> = found
        .definitions
        .iter()
        .filter(|definition| definition.name == label)
        .map(|definition| {
            dir.and_then(|dir| Some(shown_name(dir, &local_copy(&definition.file, dir)?)))
                .unwrap_or_else(|| definition.file.clone())
        })
        .collect();

    files.sort();
    files.dedup();

    let is_set = !files.is_empty() || found.names.iter().any(|name| name == label);
    is_set.then(|| files.join(", "))
}
