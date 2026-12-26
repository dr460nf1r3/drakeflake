use drakeflake_hardware::Facts;
use drakeflake_render::{OptionName, UserName, render_attr_name, split_option_name};
use drakeflake_store::{OptionIndex, PackageIndex};

use crate::recipe::Kind;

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
}

/// An option as the index knows it, or a key of a set that takes any key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    pub option: OptionName,
    pub type_name: String,
    /// The option that is evaluated for it. A set may lack the key, which would be an error.
    pub read: OptionName,
}

impl World<'_> {
    #[must_use = "only looks the option up"]
    pub fn known(&self, name: &str, home: bool) -> Option<Known> {
        let (index, name) = match (self.kind, home) {
            (Kind::Home, _) | (Kind::Nixos, false) => (self.options, name.to_owned()),
            (Kind::Nixos, true) => {
                let (user, index) = self.home?;
                (index, in_home(user, name))
            }
        };

        let option = OptionName::from(name);

        if let Some(found) = index.described(option.as_str()) {
            return (!found.read_only).then(|| Known {
                type_name: found.type_name.clone(),
                read: option.clone(),
                option,
            });
        }

        let (parent, _) = option.as_str().rsplit_once('.')?;
        let type_name = value_type(&index.described(parent)?.type_name)?.to_owned();

        Some(Known {
            type_name,
            read: parent.into(),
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
}

pub fn in_home(user: &UserName, name: &str) -> String {
    format!(
        "home-manager.users.{}.{name}",
        render_attr_name(user.as_str())
    )
}

/// The last part of an option name, without quotes.
pub fn key_of(name: &OptionName) -> Option<String> {
    split_option_name(name.as_str()).pop()
}

/// What a set that takes any key holds.
fn value_type(type_name: &str) -> Option<&str> {
    let mut rest = type_name.strip_prefix("null or ").unwrap_or(type_name);
    rest = rest.strip_prefix("lazy ").unwrap_or(rest);
    let inner = rest.strip_prefix("attribute set of ")?;

    Some(
        inner
            .strip_prefix('(')
            .and_then(|text| text.strip_suffix(')'))
            .unwrap_or(inner),
    )
}
