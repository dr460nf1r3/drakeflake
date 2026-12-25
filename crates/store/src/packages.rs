use core::str::FromStr;
use std::time::Instant;

use drakeflake_render::PackageAttr;
use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::error::ParseError;
use crate::raw::{Lenient, parse_object};
use crate::search::{Haystacks, rank};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Package {
    pub attr: PackageAttr,
    pub version: String,
    pub description: String,
}

#[derive(Debug, Default)]
pub struct PackageIndex {
    entries: Vec<Package>,
    haystacks: Haystacks,
}

impl FromStr for PackageIndex {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let started = Instant::now();
        let map = parse_object::<RawPackage>(text, "package index")?;
        let total = map.len();

        let entries: Vec<Package> = map
            .into_iter()
            .filter_map(|(attr, entry)| {
                let raw = entry.valid()?;

                Some(Package {
                    attr: PackageAttr::new(attr),
                    version: raw.version.valid().unwrap_or_default(),
                    description: raw.description.valid().unwrap_or_default(),
                })
            })
            .collect();

        let index = Self::from_entries(entries);

        log::debug!(
            "package index: {} of {} entries from {} bytes in {:?}",
            index.len(),
            total,
            text.len(),
            started.elapsed()
        );
        Ok(index)
    }
}

impl PackageIndex {
    #[must_use = "building the index is costly and has no other effect"]
    pub fn from_entries(mut entries: Vec<Package>) -> Self {
        entries.sort_by(|left, right| left.attr.cmp(&right.attr));
        let haystacks = Haystacks::new(
            entries
                .iter()
                .map(|entry| (entry.attr.as_str(), entry.description.as_str())),
        );

        Self { entries, haystacks }
    }

    #[must_use = "counting has no other effect"]
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use = "checking emptiness has no other effect"]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[must_use = "the lookup has no other effect"]
    pub fn entry(&self, index: usize) -> Option<&Package> {
        self.entries.get(index)
    }

    /// Sorted by attribute.
    pub fn iter(&self) -> impl Iterator<Item = &Package> {
        self.entries.iter()
    }

    #[must_use = "the lookup has no other effect"]
    pub fn position(&self, attr: &PackageAttr) -> Option<usize> {
        self.entries
            .binary_search_by(|entry| entry.attr.cmp(attr))
            .ok()
    }

    #[must_use = "the lookup has no other effect"]
    pub fn entry_by_attr(&self, attr: &PackageAttr) -> Option<&Package> {
        let index = self.position(attr)?;
        self.entries.get(index)
    }

    #[must_use = "the lookup has no other effect"]
    pub fn contains(&self, attr: &PackageAttr) -> bool {
        self.position(attr).is_some()
    }

    #[must_use = "the ranked matches are the only result of the search"]
    pub fn search(&self, query: &str) -> Vec<usize> {
        rank(query, self.entries.len(), |index| self.haystacks.get(index))
    }
}

#[derive(Deserialize)]
struct RawPackage {
    #[serde(default, rename = "v")]
    version: Lenient<String>,
    #[serde(default, rename = "d")]
    description: Lenient<String>,
    #[serde(flatten)]
    _rest: IgnoredAny,
}
