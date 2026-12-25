//! The search index of `KRunner`, which it makes from the other answers of the cache.

use std::fs;
use std::time::UNIX_EPOCH;

use drakeflake_flake::OptionSource;
use drakeflake_fs::fnv1a_hex;

use super::{Cache, FINGERPRINT_FILE, OPTIONS_FILE, PACKAGES_FILE, VALUES_FILE, tree_file};

const SEARCH_FILE: &str = "krunner.tsv";

impl Cache {
    #[must_use = "only reads the cache"]
    pub fn search_index(&self) -> Option<String> {
        self.read(SEARCH_FILE)
    }

    /// A failed write is logged, and the next start makes the index again.
    pub fn store_search_index(&self, text: &str) {
        self.write(SEARCH_FILE, text).ok();
    }

    /// Changes whenever the options, values, packages or Home Manager users change.
    #[must_use = "only reads the cache"]
    pub fn stamp(&self) -> String {
        let Some(dir) = &self.dir else {
            return String::new();
        };

        let files =
            |tree: &OptionSource| [OPTIONS_FILE, VALUES_FILE].map(|name| tree_file(tree, name));

        let mut names = files(&OptionSource::System).to_vec();
        names.push(PACKAGES_FILE.to_owned());

        for user in self.home_users().unwrap_or_default() {
            names.extend(files(&OptionSource::HomeManager(user)));
        }

        let states: Vec<String> = names
            .into_iter()
            .map(|name| {
                let state = fs::metadata(dir.join(&name)).ok().and_then(|found| {
                    let changed = found.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
                    Some((found.len(), changed))
                });

                format!("{name} {state:?}")
            })
            .collect();

        fnv1a_hex(states.join("\n").as_bytes())
    }

    /// `false` while an evaluation writes the answers one after the other.
    #[must_use = "only reads the cache"]
    pub fn changed_since(&self, stamp: &str) -> bool {
        self.contains(FINGERPRINT_FILE) && self.stamp() != stamp
    }
}

#[cfg(test)]
mod tests;
