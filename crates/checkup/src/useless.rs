//! Settings that change nothing: the option has the same value without them.

use std::collections::BTreeSet;

use drakeflake_edit::{ImportedBy, Module, Remark, dotted, plain_settings};
use drakeflake_flake::{SetOption, store_relative};
use drakeflake_render::{OptionName, UserName, split_option_name};
use drakeflake_validate::site_at;
use serde_json::Value;

use crate::FLAKE_FILE;
use crate::finding::{Finding, Fix, Kind};
use crate::inputs::SourceFile;

const HOME_MANAGER: [&str; 2] = ["home-manager", "users"];
/// The marks of `simplify.nix` for what it does not read. Two of them can stand for different values.
const UNREAD: [&str; 2] = ["_drakeflakeOpaque", drakeflake_validate::ERROR_KEY];

/// They say something about the machine or its data, whatever their default is.
const KEPT: [&str; 3] = [
    "system.stateVersion",
    "home.stateVersion",
    "networking.hostName",
];
const KEPT_SETS: [&str; 2] = ["assertions", "warnings"];

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Useless {
    pub reason: Reason,
    pub remark: Option<Remark>,
    /// Why the app cannot change the file.
    pub refusal: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    Default,
    /// These files give the option the same value.
    SetTwice(Vec<String>),
    /// The settings of these files have a higher priority.
    Overridden(Vec<String>),
}

/// A setting in a file of the user that can be taken out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub file: String,
    pub loc: Vec<String>,
    pub name: OptionName,
    pub start: usize,
    pub remark: Option<Remark>,
}

struct Set<'a> {
    option: &'a SetOption,
    /// The names of the files of its definitions.
    files: Vec<String>,
}

struct Read<'a> {
    options: Vec<Set<'a>>,
    /// Which files the system and each user import, as far as their settings tell.
    imported: BTreeSet<(Option<&'a str>, String)>,
}

impl<'a> Read<'a> {
    fn new(options: &'a [SetOption], own_name: impl Fn(&str) -> Option<String>) -> Self {
        let options: Vec<Set<'_>> = options
            .iter()
            .map(|option| Set {
                option,
                files: option
                    .definitions
                    .iter()
                    .map(|definition| {
                        let file = definition.file.as_str();

                        own_name(file)
                            .unwrap_or_else(|| store_relative(file).unwrap_or(file).to_owned())
                    })
                    .collect(),
            })
            .collect();

        let imported = options
            .iter()
            .flat_map(|set| set.files.iter().map(|file| (set.user(), file.clone())))
            .collect();

        Self { options, imported }
    }

    /// The full name of the option, and why no place that imports the file needs the setting.
    fn reason(&self, candidate: &Candidate, module: Module<'_>) -> Option<(OptionName, Reason)> {
        let mut found = None;

        for set in &self.options {
            if !self.imports(set.user(), &candidate.file) {
                continue;
            }

            let name = set.name();

            if module.stands_for(&candidate.name, &name) {
                let reason = set.reason(&candidate.file)?;
                found.get_or_insert((name, reason));
            }
        }

        found
    }

    fn imported_by(&self, file: &str) -> ImportedBy {
        if self.imports(None, file) {
            ImportedBy::System
        } else {
            ImportedBy::HomeManager
        }
    }

    fn imports(&self, user: Option<&str>, file: &str) -> bool {
        self.imported.contains(&(user, file.to_owned()))
    }
}

impl<'a> Set<'a> {
    fn user(&self) -> Option<&'a str> {
        self.option.user.as_ref().map(UserName::as_str)
    }

    fn name(&self) -> OptionName {
        let parts: Vec<String> = self
            .user()
            .into_iter()
            .flat_map(|user| HOME_MANAGER.into_iter().chain([user]))
            .map(str::to_owned)
            .chain(self.option.loc.iter().cloned())
            .collect();

        dotted(&parts).into()
    }

    fn reason(&self, file: &str) -> Option<Reason> {
        let others = || {
            let names: BTreeSet<&String> =
                self.files.iter().filter(|other| *other != file).collect();

            names.into_iter().cloned().collect::<Vec<_>>()
        };

        let mut own = self
            .files
            .iter()
            .zip(&self.option.definitions)
            .filter(|(name, _)| *name == file);

        match (own.next(), own.next()) {
            (None, _) => (!self.files.is_empty()).then(|| Reason::Overridden(others())),
            (Some((_, definition)), None) => {
                let same = definition.without.as_ref() == Some(&self.option.value)
                    && is_known(&self.option.value);

                same.then(|| match others() {
                    others if others.is_empty() => Reason::Default,
                    others => Reason::SetTwice(others),
                })
            }
            (Some(_), Some(_)) => None,
        }
    }
}

#[must_use = "only reads the files"]
pub fn candidates(files: &[SourceFile]) -> Vec<Candidate> {
    files
        .iter()
        .filter(|file| file.name != FLAKE_FILE)
        .flat_map(|file| {
            let settings = plain_settings(&file.text).unwrap_or_default();

            settings.into_iter().map(|setting| Candidate {
                file: file.name.clone(),
                loc: split_option_name(setting.name.as_str()),
                name: setting.name,
                start: setting.start,
                remark: setting.remark,
            })
        })
        .filter(|candidate| !is_kept(&candidate.loc))
        .collect()
}

/// `own_name` gives the name of a file of the store that is a copy of one in `files`.
pub fn useless_findings(
    files: &[SourceFile],
    candidates: &[Candidate],
    options: &[SetOption],
    own_name: impl Fn(&str) -> Option<String>,
) -> Vec<Finding> {
    let read = Read::new(options, own_name);
    let mut findings: Vec<Finding> = Vec::new();

    for candidate in candidates {
        let Some(file) = files.iter().find(|file| file.name == candidate.file) else {
            continue;
        };

        let imported_by = read.imported_by(&file.name);

        let Some((option, reason)) = read.reason(candidate, Module::new(&file.text, imported_by))
        else {
            continue;
        };

        // One of two equal settings has to stay.
        if matches!(reason, Reason::SetTwice(_)) {
            findings.retain(|other| {
                other.text != option.as_str()
                    || !matches!(&other.kind, Kind::Useless(useless) if matches!(useless.reason, Reason::SetTwice(_)))
            });
        }

        findings.push(Finding {
            kind: Kind::Useless(Useless {
                reason,
                remark: candidate.remark,
                refusal: None,
            }),
            file: candidate.file.clone(),
            site: site_at(&file.text, candidate.start),
            text: option.to_string(),
            fix: Some(Fix::RemoveSetting {
                option,
                imported_by,
            }),
        });
    }

    findings
}

fn is_kept(loc: &[String]) -> bool {
    let below_user = loc
        .iter()
        .map(String::as_str)
        .take(2)
        .eq(HOME_MANAGER)
        .then(|| loc.get(3..))
        .flatten();

    let local = below_user.unwrap_or(loc);

    KEPT.contains(&local.join(".").as_str())
        || local
            .first()
            .is_some_and(|first| KEPT_SETS.contains(&first.as_str()))
}

fn is_known(value: &Value) -> bool {
    match value {
        Value::Object(entries) => entries
            .iter()
            .all(|(name, entry)| !UNREAD.contains(&name.as_str()) && is_known(entry)),
        Value::Array(items) => items.iter().all(is_known),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => true,
    }
}

#[cfg(test)]
mod tests;
