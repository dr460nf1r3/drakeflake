mod raw;

use core::cmp::Reverse;
use core::str::FromStr;
use std::collections::BTreeMap;
use std::time::Instant;

use drakeflake_render::{OptionName, attr_separators};

use self::raw::RawOption;
use crate::error::ParseError;
use crate::raw::parse_object;
use crate::search::{Haystacks, rank};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OptionDecl {
    pub name: OptionName,
    pub description: String,
    pub type_name: String,
    pub default_text: Option<String>,
    pub example_text: Option<String>,
    pub declarations: Vec<String>,
    pub read_only: bool,
    pub templated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespaceCount {
    pub name: String,
    pub count: usize,
}

impl OptionDecl {
    #[must_use = "the summary is only computed"]
    pub fn summary(&self) -> String {
        let first = self.description.split("\n\n").next().unwrap_or_default();
        let joined = first.split_whitespace().collect::<Vec<_>>().join(" ");

        strip_roles(&joined)
    }

    #[must_use = "the namespace is only computed"]
    pub fn namespace(&self) -> &str {
        let name = self.name.as_str();

        attr_separators(name)
            .next()
            .and_then(|dot| name.get(..dot))
            .unwrap_or(name)
    }
}

#[derive(Debug, Default)]
pub struct OptionIndex {
    entries: Vec<OptionDecl>,
    haystacks: Haystacks,
}

impl FromStr for OptionIndex {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let started = Instant::now();
        let map = parse_object::<RawOption>(text, "options.json")?;
        let total = map.len();

        let entries: Vec<OptionDecl> = map
            .into_iter()
            .filter_map(|(name, entry)| entry.valid()?.into_option(name))
            .collect();

        let index = Self::from_entries(entries);

        log::debug!(
            "option index: {} of {} entries from {} bytes in {:?}",
            index.len(),
            total,
            text.len(),
            started.elapsed()
        );
        Ok(index)
    }
}

impl OptionIndex {
    #[must_use = "building the index is costly and has no other effect"]
    pub fn from_entries(mut entries: Vec<OptionDecl>) -> Self {
        entries.sort_by(|left, right| left.name.cmp(&right.name));
        let haystacks = Haystacks::new(
            entries
                .iter()
                .map(|entry| (entry.name.as_str(), entry.description.as_str())),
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
    pub fn entry(&self, index: usize) -> Option<&OptionDecl> {
        self.entries.get(index)
    }

    /// Sorted by name.
    pub fn iter(&self) -> impl Iterator<Item = &OptionDecl> {
        self.entries.iter()
    }

    #[must_use = "the lookup has no other effect"]
    pub fn get(&self, name: &str) -> Option<&OptionDecl> {
        let index = self
            .entries
            .binary_search_by(|entry| entry.name.as_str().cmp(name))
            .ok()?;

        self.entries.get(index)
    }

    #[must_use = "the ranked matches are the only result of the search"]
    pub fn search(&self, query: &str, keep: impl Fn(&OptionDecl) -> bool) -> Vec<usize> {
        rank(query, self.entries.len(), |index| {
            self.entries
                .get(index)
                .is_some_and(&keep)
                .then(|| self.haystacks.get(index))
                .flatten()
        })
    }

    #[must_use = "counting the namespaces has no other effect"]
    pub fn namespaces(&self) -> Vec<NamespaceCount> {
        self.namespaces_by(OptionDecl::namespace)
    }

    #[must_use = "counting the namespaces has no other effect"]
    pub fn namespaces_by<'a>(
        &'a self,
        key: impl Fn(&'a OptionDecl) -> &'a str,
    ) -> Vec<NamespaceCount> {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();

        for entry in &self.entries {
            *counts.entry(key(entry)).or_default() += 1;
        }

        let mut sorted: Vec<NamespaceCount> = counts
            .into_iter()
            .map(|(name, count)| NamespaceCount {
                name: name.to_owned(),
                count,
            })
            .collect();

        // Stable, so equal counts keep the name order of the map.
        sorted.sort_by_key(|entry| Reverse(entry.count));
        sorted
    }
}

#[must_use = "the stripped text is the only result"]
pub fn strip_roles(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some((before, after)) = rest.split_once('{') {
        let role_code = after
            .split_once('}')
            .filter(|(role, _)| !role.is_empty() && role.chars().all(|ch| ch.is_ascii_lowercase()))
            .and_then(|(_, tail)| tail.strip_prefix('`'));

        out.push_str(before);

        if let Some(code) = role_code {
            if let Some((inner, remainder)) = code.split_once('`') {
                out.push_str(inner);
                rest = remainder;
            } else {
                out.push_str(code);
                rest = "";
            }
        } else {
            out.push('{');
            rest = after;
        }
    }

    out.push_str(rest);
    out
}
