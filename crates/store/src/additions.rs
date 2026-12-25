//! Which options an update adds next to what a configuration already uses.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use drakeflake_render::{OptionName, attr_separators};

use crate::options::{OptionDecl, OptionIndex};

pub const ENABLE: &str = ".enable";

/// A name part that more modules share says nothing about what belongs together, such as `server`.
const COMMON: usize = 4;

const SHORTEST_WORD: usize = 4;

/// The options of the system or of one Home Manager user.
#[derive(Debug)]
pub struct OptionSide<'a> {
    /// Empty for the system, `home-manager.users.<name>.` for a user.
    pub prefix: &'a str,
    pub newer: &'a OptionIndex,
    pub older: &'a BTreeSet<String>,
    pub set: Vec<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    /// The module is used, or the one it is part of.
    InUse(String),
    Installed(String),
    /// Shares a name part with this module, which is used.
    Related(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Addition {
    pub name: OptionName,
    pub summary: String,
    pub type_name: String,
    pub reason: Reason,
    /// How many more options the new module brings.
    pub more: usize,
}

struct Known<'a> {
    side: &'a OptionSide<'a>,
    modules: HashSet<&'a str>,
    used: HashSet<&'a str>,
}

impl<'a> Known<'a> {
    fn of(side: &'a OptionSide<'a>) -> Self {
        let names = side.older.iter().map(String::as_str);
        let modules = modules(
            names.chain(side.newer.iter().map(|entry| entry.name.as_str())),
            side.prefix,
        );

        let used = side
            .set
            .iter()
            .filter_map(|name| home(name.strip_prefix(side.prefix)?, &modules))
            .collect();

        Self {
            side,
            modules,
            used,
        }
    }

    fn additions(
        &self,
        packages: &BTreeSet<String>,
        related: &HashMap<String, &str>,
    ) -> Vec<Addition> {
        let mut found = Vec::new();
        let mut added: BTreeMap<&str, Vec<&OptionDecl>> = BTreeMap::new();

        for entry in self.side.newer.iter() {
            let name = entry.name.as_str();

            if entry.templated || entry.read_only || self.side.older.contains(name) {
                continue;
            }

            let Some(relative) = name.strip_prefix(self.side.prefix) else {
                continue;
            };

            if let Some(module) = self.added_module(relative) {
                added.entry(module).or_default().push(entry);
                continue;
            }

            let module = home(relative, &self.modules).filter(|module| self.used.contains(module));

            found.extend(module.map(|module| addition(entry, Reason::InUse(module.to_owned()), 0)));
        }

        found.extend(added.into_iter().filter_map(|(module, entries)| {
            let reason = self.reason(module, packages, related)?;
            let switch = format!("{}{module}{ENABLE}", self.side.prefix);
            let entry = entries.iter().find(|entry| entry.name == switch.as_str())?;

            Some(addition(entry, reason, entries.len() - 1))
        }));
        found
    }

    /// The outermost module around the option that the older side does not have.
    fn added_module<'n>(&self, name: &'n str) -> Option<&'n str> {
        ancestors(name).find(|module| {
            self.modules.contains(module)
                && !self
                    .side
                    .older
                    .contains(&format!("{}{module}{ENABLE}", self.side.prefix))
        })
    }

    fn reason(
        &self,
        module: &str,
        packages: &BTreeSet<String>,
        related: &HashMap<String, &str>,
    ) -> Option<Reason> {
        let (parent, last) = split_last(module)?;

        if self.used.contains(parent) {
            return Some(Reason::InUse(parent.to_owned()));
        }

        if packages.contains(last) {
            return Some(Reason::Installed(last.to_owned()));
        }

        core::iter::once(last)
            .chain(words(last))
            .find_map(|word| related.get(word))
            .map(|used| Reason::Related((*used).to_owned()))
    }
}

/// Sorted by how sure the reason is, then by name.
#[must_use = "the additions are only computed"]
pub fn additions(sides: &[OptionSide<'_>], packages: &BTreeSet<String>) -> Vec<Addition> {
    let known: Vec<Known<'_>> = sides.iter().map(Known::of).collect();
    let related = related_names(&known);
    let mut found: Vec<Addition> = known
        .iter()
        .flat_map(|known| known.additions(packages, &related))
        .collect();

    found.sort_by(|left, right| {
        rank(&left.reason)
            .cmp(&rank(&right.reason))
            .then_with(|| left.name.cmp(&right.name))
    });
    found
}

/// The modules in use, without the prefix of their side. Without an `enable` option it is the group of the option.
#[must_use = "the modules are only computed"]
pub fn modules_in_use<'a>(
    names: &BTreeSet<String>,
    prefix: &str,
    set: &[&'a str],
) -> HashSet<&'a str> {
    let modules = modules(names.iter().map(String::as_str), prefix);

    set.iter()
        .filter_map(|name| home(name.strip_prefix(prefix)?, &modules))
        .collect()
}

/// From a name part to the used module that has it.
fn related_names<'a>(known: &[Known<'a>]) -> HashMap<String, &'a str> {
    let mut shared: HashMap<&str, HashSet<&str>> = HashMap::new();

    for (last, word) in known
        .iter()
        .flat_map(|known| &known.modules)
        .filter_map(|module| split_last(module))
        .flat_map(|(_, last)| words(last).map(move |word| (last, word)))
    {
        shared.entry(word).or_default().insert(last);
    }

    let mut used: Vec<&str> = known
        .iter()
        .flat_map(|known| known.used.intersection(&known.modules).copied())
        .collect();

    used.sort_unstable();

    let mut related = HashMap::new();

    for module in used {
        let Some((_, last)) = split_last(module) else {
            continue;
        };

        let telling =
            words(last).filter(|word| shared.get(word).is_none_or(|names| names.len() <= COMMON));

        for word in core::iter::once(last).chain(telling) {
            related.entry(word.to_owned()).or_insert(module);
        }
    }

    related
}

fn modules<'n>(names: impl Iterator<Item = &'n str>, prefix: &str) -> HashSet<&'n str> {
    names
        .filter_map(|name| name.strip_prefix(prefix)?.strip_suffix(ENABLE))
        .filter(|module| split_last(module).is_some())
        .collect()
}

/// The closest module around the option, else the group it is in.
fn home<'n>(name: &'n str, modules: &HashSet<&str>) -> Option<&'n str> {
    let mut around: Vec<&str> = ancestors(name).collect();
    let group = around.last().copied();

    around.reverse();
    around
        .into_iter()
        .find(|ancestor| modules.contains(ancestor))
        .or(group)
}

/// From the outermost, and only those with at least two parts.
fn ancestors(name: &str) -> impl Iterator<Item = &str> {
    attr_separators(name)
        .skip(1)
        .filter_map(|dot| name.get(..dot))
}

pub fn split_last(module: &str) -> Option<(&str, &str)> {
    let dot = attr_separators(module).last()?;

    Some((module.get(..dot)?, module.get(dot + 1..)?))
}

fn words(name: &str) -> impl Iterator<Item = &str> {
    name.split(['-', '_'])
        .filter(|word| word.len() >= SHORTEST_WORD)
}

const fn rank(reason: &Reason) -> u8 {
    match reason {
        Reason::InUse(_) => 0,
        Reason::Installed(_) => 1,
        Reason::Related(_) => 2,
    }
}

fn addition(entry: &OptionDecl, reason: Reason, more: usize) -> Addition {
    Addition {
        name: entry.name.clone(),
        summary: entry.summary(),
        type_name: entry.type_name.clone(),
        reason,
        more,
    }
}

#[cfg(test)]
mod tests;
