use std::path::{Path, PathBuf};

use crate::health::PROFILES;

const CURRENT_SYSTEM: &str = "/run/current-system";

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Specialisations {
    pub names: Vec<String>,
    /// Empty while the system runs without one.
    pub running: String,
}

impl Specialisations {
    /// `true` when they changed.
    pub(crate) fn refresh(&mut self) -> bool {
        let found = Self::read(Path::new(CURRENT_SYSTEM), Path::new(PROFILES));
        let changed = *self != found;
        *self = found;

        changed
    }

    fn read(current: &Path, profiles: &Path) -> Self {
        let Ok(running) = current.canonicalize() else {
            return Self::default();
        };

        let own = specialisations(&running);

        if !own.is_empty() {
            return Self {
                names: own.into_iter().map(|(name, _)| name).collect(),
                running: String::new(),
            };
        }

        // A specialisation lists none itself, so its generation is looked up.
        entries(profiles)
            .map(|link| specialisations(&link))
            .find_map(|found| {
                let active = found
                    .iter()
                    .find(|(_, system)| system.canonicalize().is_ok_and(|path| path == running))?;

                Some(Self {
                    running: active.0.clone(),
                    names: found.into_iter().map(|(name, _)| name).collect(),
                })
            })
            .unwrap_or_default()
    }
}

fn specialisations(system: &Path) -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = entries(&system.join("specialisation"))
        .filter_map(|path| Some((path.file_name()?.to_str()?.to_owned(), path)))
        .collect();

    found.sort();
    found
}

/// A system without specialisations may lack the folder.
fn entries(folder: &Path) -> impl Iterator<Item = PathBuf> {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
}

#[cfg(test)]
mod tests;
