//! What a file in `data` holds. `docs/agents/recipes.md` explains each part.

mod need;
mod question;

use std::collections::{BTreeMap, BTreeSet};

use drakeflake_render::{OptionName, PackageAttr, UserName};
pub use need::Need;
pub use question::{Check, Question, QuestionKind, When};
use serde::{Deserialize, Serialize};

pub const YES: &str = "yes";
pub const NO: &str = "no";
/// The answers to the question for whom a recipe is.
pub const SYSTEM: &str = "system";
pub const HOME: &str = "home";
/// Every condition can name the kind of the configuration, as if it were a question.
pub const KIND: &str = "kind";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    Apps,
    Audio,
    Backup,
    Desktop,
    Development,
    Devices,
    Gaming,
    Graphics,
    Language,
    Laptop,
    Networking,
    Printing,
    Security,
    Server,
    System,
    Terminal,
    Virtualisation,
}

/// What the loaded configuration is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Nixos,
    Darwin,
    /// Home Manager without NixOS or nix-darwin.
    Home,
}

impl Kind {
    #[must_use = "only looks at the kind"]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Nixos => "nixos",
            Self::Darwin => "darwin",
            Self::Home => "home",
        }
    }
}

/// What the user has to do before the new settings count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Effect {
    Login,
    Reboot,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub id: String,
    pub category: Category,
    pub title: String,
    pub summary: String,
    /// English words that the search finds.
    pub keywords: String,
    pub kinds: Vec<Kind>,
    pub effect: Option<Effect>,
    /// Without it the recipe makes no sense.
    pub needs: Option<Need>,
    #[serde(default, rename = "unfree")]
    pub unfree: Vec<Unfree>,
    #[serde(default, rename = "input")]
    pub inputs: Vec<Input>,
    #[serde(default, rename = "question")]
    pub questions: Vec<Question>,
    #[serde(default, rename = "set")]
    pub settings: Vec<Setting>,
    #[serde(default, rename = "package")]
    pub packages: Vec<Package>,
    #[serde(default, rename = "group")]
    pub groups: Vec<UserGroup>,
    #[serde(default, rename = "exclude")]
    pub excludes: Vec<Exclude>,
    #[serde(default, rename = "refuse")]
    pub refusals: Vec<Refuse>,
    #[serde(default, rename = "note")]
    pub notes: Vec<Note>,
    #[serde(default, rename = "step")]
    pub steps: Vec<Step>,
}

/// A package that a module pulls in, whose licence nixpkgs refuses by default.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unfree {
    pub attr: PackageAttr,
    #[serde(default)]
    pub when: When,
}

/// A flake whose module brings options that nixpkgs does not have.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub id: String,
    /// An address such as `github:owner/repo`.
    pub flake: String,
    /// Its name below `nixosModules`, `darwinModules` or `homeModules`.
    pub module: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    /// The first one the loaded configuration knows is used.
    pub options: Vec<String>,
    /// As typed in the app, by the type of the option. Either this or `nix` is given.
    pub input: Option<String>,
    /// An expression, for what no typed value can say.
    pub nix: Option<String>,
    /// The type of a key that no option describes.
    #[serde(rename = "type")]
    pub type_name: Option<String>,
    /// The `Input` that brings the option.
    pub from: Option<String>,
    /// It is only set while this option is on.
    pub on: Option<String>,
    #[serde(default)]
    pub home: bool,
    #[serde(default)]
    pub when: When,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub attr: PackageAttr,
    #[serde(default)]
    pub home: bool,
    #[serde(default)]
    pub when: When,
}

/// A group the user joins.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserGroup {
    pub name: String,
    /// Its members can become root.
    #[serde(default)]
    pub root: bool,
    #[serde(default)]
    pub when: When,
}

/// An option that must not be on.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exclude {
    pub option: OptionName,
    #[serde(default)]
    pub when: When,
}

/// Answers that would do harm together.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refuse {
    pub text: String,
    /// One of these with a value makes the answers safe.
    #[serde(default)]
    pub unless: Vec<String>,
    pub when: When,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub text: String,
    #[serde(default)]
    pub when: When,
}

/// Something the user does by hand.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: String,
    pub text: String,
    /// For a terminal.
    #[serde(default)]
    pub command: String,
    /// A line for a Nix file of the user.
    #[serde(default)]
    pub line: String,
    /// It comes before "Review and Apply".
    #[serde(default)]
    pub before: bool,
    /// Nothing can be staged until it is ticked.
    #[serde(default)]
    pub must: bool,
    #[serde(default)]
    pub when: When,
}

/// Options of which only one can be on.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub title: String,
    pub options: Vec<OptionName>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Groups {
    pub group: Vec<Group>,
}

/// What the user chose on the page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choices {
    #[serde(default)]
    pub answers: BTreeMap<String, String>,
    /// For whom the settings of one user are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<UserName>,
    /// Settings that stay as they are.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub kept: BTreeSet<OptionName>,
    /// Settings in the way, turned off in the same change.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub off: BTreeSet<OptionName>,
}

impl Recipe {
    /// The question whose answer brings a part in, which is the last one that its condition names.
    #[must_use = "only looks the question up"]
    pub fn cause(&self, when: &When) -> Option<&Question> {
        self.questions
            .iter()
            .rev()
            .find(|question| when.questions().any(|named| named == question.id))
    }
}

pub fn parse(text: &str) -> Result<Recipe, toml::de::Error> {
    toml::from_str(text)
}

pub fn parse_groups(text: &str) -> Result<Groups, toml::de::Error> {
    toml::from_str(text)
}
