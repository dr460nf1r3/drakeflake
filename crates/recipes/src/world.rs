use std::collections::BTreeMap;

use drakeflake_hardware::Facts;
use drakeflake_render::{
    OptionName, UserName, attr_separators, render_attr_name, split_option_name,
};
use drakeflake_store::{OptionIndex, PackageIndex};
use serde_json::Value;

use crate::recipe::Kind;

const FREE: [&str; 9] = [
    "open submodule",
    "attribute set",
    "lazy attribute set",
    "json value",
    "yaml",
    "toml",
    "ini",
    "anything",
    "raw value",
];
/// For a key whose type nobody tells. The app takes an expression for it.
pub const UNKNOWN_TYPE: &str = "unspecified value";

pub const HOME_USER: &str = "home.username";
pub const HOME_FOLDER: &str = "home.homeDirectory";

/// What the loaded configuration offers.
#[derive(Debug, Clone, Copy)]
pub struct World<'a> {
    pub kind: Kind,
    pub options: &'a OptionIndex,
    /// The selected user of Home Manager, with the options of that home.
    pub home: Option<(&'a UserName, &'a OptionIndex)>,
    pub packages: &'a PackageIndex,
    pub users: &'a [UserName],
    /// `None` when the configuration is not the one of this computer.
    pub facts: Option<&'a Facts>,
    /// `None` until the configuration was evaluated.
    pub values: Option<&'a BTreeMap<OptionName, Value>>,
    /// The names of the secrets that sops-nix puts on the system.
    pub secrets: &'a [String],
    pub flake: Option<&'a str>,
}

/// An option as the index knows it, or a key of a set that takes any key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    pub option: OptionName,
    pub type_name: String,
    /// The option that is evaluated for it. A set may lack the key, which would be an error.
    pub read: OptionName,
    /// Its value while nobody sets it, as the documentation writes it.
    pub default: Option<String>,
}

impl World<'_> {
    #[must_use = "only looks the option up"]
    pub fn known(&self, name: &str, home: bool) -> Option<Known> {
        let (index, name) = match (self.kind, home) {
            (Kind::Home, _) | (Kind::Nixos | Kind::Darwin, false) => {
                (self.options, name.to_owned())
            }
            (Kind::Nixos | Kind::Darwin, true) => {
                let (user, index) = self.home?;
                (index, in_home(user, name))
            }
        };

        let option = OptionName::from(name);

        if let Some(found) = index.described(option.as_str()) {
            return (!found.read_only).then(|| Known {
                type_name: found.type_name.clone(),
                read: option.clone(),
                default: found.default_text.clone(),
                option,
            });
        }

        let ends: Vec<usize> = attr_separators(option.as_str()).collect();

        let (depth, read, parent) = ends.iter().rev().enumerate().find_map(|(at, end)| {
            let read = option.as_str().get(..*end)?;
            Some((at + 1, read, index.described(read)?))
        })?;

        let mut type_name = parent.type_name.as_str();

        for _ in 0..depth {
            type_name = match value_type(type_name) {
                Some(inner) => inner,
                None if is_free(type_name) => UNKNOWN_TYPE,
                None => return None,
            };
        }

        Some(Known {
            type_name: type_name.to_owned(),
            read: read.into(),
            default: None,
            option,
        })
    }

    /// The names TLP uses. It knows two batteries, and calls the main one `BAT0` when the kernel
    /// has another name for it.
    #[must_use = "only reads the facts"]
    pub fn batteries(&self) -> Option<Vec<&'static str>> {
        let mut names: Vec<&str> = self
            .facts?
            .batteries
            .iter()
            .flatten()
            .map(|name| if name == "BAT1" { "BAT1" } else { "BAT0" })
            .collect();

        names.sort_unstable();
        names.dedup();
        Some(names)
    }

    /// The login name and the home folder of a user, where a configuration of Home Manager alone
    /// names its own.
    #[must_use = "only looks the names up"]
    pub fn person(&self, user: Option<&UserName>) -> (Option<String>, Option<String>) {
        let evaluated = |name: &OptionName| {
            let value = self.values?.get(name)?.as_str()?;
            Some(value.to_owned())
        };

        let folder = match self.kind {
            Kind::Home => {
                return (evaluated(&HOME_USER.into()), evaluated(&HOME_FOLDER.into()));
            }
            Kind::Nixos => "/home",
            Kind::Darwin => "/Users",
        };

        let home = user.map(|user| {
            evaluated(&home_option(user)).unwrap_or_else(|| format!("{folder}/{user}"))
        });

        (user.map(UserName::to_string), home)
    }

    #[must_use = "only looks the value up"]
    pub fn is_on(&self, option: &str) -> bool {
        self.known(option, false)
            .zip(self.values)
            .and_then(|(known, values)| known.value(values)?.as_bool())
            .unwrap_or_default()
    }
}

impl Known {
    /// The value of the option in what was evaluated for it.
    #[must_use = "only looks the value up"]
    pub fn value<'v>(&self, values: &'v BTreeMap<OptionName, Value>) -> Option<&'v Value> {
        let depth = split_option_name(self.read.as_str()).len();

        split_option_name(self.option.as_str())
            .iter()
            .skip(depth)
            .try_fold(values.get(&self.read)?, |value, key| value.get(key))
    }
}

pub fn home_option(user: &UserName) -> OptionName {
    format!("users.users.{}.home", render_attr_name(user.as_str())).into()
}

pub fn in_home(user: &UserName, name: &str) -> String {
    format!(
        "home-manager.users.{}.{name}",
        render_attr_name(user.as_str())
    )
}

/// What a set that takes any key holds.
fn value_type(type_name: &str) -> Option<&str> {
    let rest = without(first(type_name), "null or ");
    let rest = without(rest, "open submodule of ");
    let inner = without(rest, "lazy ").strip_prefix("attribute set of ")?;
    Some(bare(inner))
}

/// Of a type such as `(attribute set of string) or list of string`, the part in parentheses.
fn first(text: &str) -> &str {
    let mut depth = 0_i32;

    let end = text.find(|ch| {
        depth += match ch {
            '(' => 1_i32,
            ')' => -1_i32,
            _ => 0_i32,
        };
        depth == 0_i32
    });

    end.and_then(|end| text.split_at_checked(end))
        .filter(|(_, rest)| rest.starts_with(") or "))
        .and_then(|(group, _)| group.strip_prefix('('))
        .unwrap_or(text)
}

fn without<'a>(text: &'a str, start: &str) -> &'a str {
    text.strip_prefix(start).map_or(text, bare)
}

fn bare(text: &str) -> &str {
    text.strip_prefix('(')
        .and_then(|text| text.strip_suffix(')'))
        .unwrap_or(text)
}

fn is_free(type_name: &str) -> bool {
    let name = type_name.to_lowercase();
    name == UNKNOWN_TYPE || FREE.iter().any(|free| name.starts_with(free))
}
