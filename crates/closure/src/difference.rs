use std::collections::{BTreeMap, BTreeSet};

use crate::name::StoreName;
use crate::timeline::is_package;

/// A package that is new, gone or there in another version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    pub name: String,
    /// Empty when the package is new.
    pub old: Vec<String>,
    /// Empty when the package is gone.
    pub new: Vec<String>,
    pub old_size: u64,
    pub new_size: u64,
}

#[derive(Default)]
struct Found {
    versions: BTreeSet<String>,
    size: u64,
}

impl Difference {
    fn of(name: String, old: Found, new: Found) -> Self {
        Self {
            name,
            old: old.versions.into_iter().collect(),
            new: new.versions.into_iter().collect(),
            old_size: old.size,
            new_size: new.size,
        }
    }
}

/// Compares two closures, each given as its store paths with their sizes.
#[must_use = "only compares"]
pub fn difference<'a>(
    before: impl IntoIterator<Item = (&'a str, u64)>,
    after: impl IntoIterator<Item = (&'a str, u64)>,
) -> Vec<Difference> {
    let mut before = packages(before);

    let mut found: Vec<Difference> = packages(after)
        .into_iter()
        .filter_map(|(name, new)| {
            let old = before.remove(&name).unwrap_or_default();
            (old.versions != new.versions).then(|| Difference::of(name, old, new))
        })
        .collect();

    found.extend(
        before
            .into_iter()
            .map(|(name, old)| Difference::of(name, old, Found::default())),
    );

    found.sort_unstable_by(|first, second| first.name.cmp(&second.name));
    found
}

fn packages<'a>(paths: impl IntoIterator<Item = (&'a str, u64)>) -> BTreeMap<String, Found> {
    let mut found: BTreeMap<String, Found> = BTreeMap::new();

    for (path, size) in paths {
        let name = StoreName::of(path);

        if is_package(&name) {
            let release = name.release().to_owned();
            let package = found.entry(name.name).or_default();
            package.versions.insert(release);
            package.size += size;
        }
    }

    found
}

#[cfg(test)]
mod tests;
