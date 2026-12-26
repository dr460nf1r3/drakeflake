//! What a file in `data` holds.

use std::collections::{BTreeMap, BTreeSet};

use drakeflake_render::{OptionName, PackageAttr, UserName};
use serde::{Deserialize, Serialize};

pub const YES: &str = "yes";
pub const NO: &str = "no";
/// The answers to the question for whom a recipe is.
pub const SYSTEM: &str = "system";
pub const HOME: &str = "home";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    Apps,
    Gaming,
    Laptop,
}

/// What the loaded configuration is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Nixos,
    /// Home Manager without NixOS.
    Home,
}

/// What the user has to do before the new settings count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Effect {
    Login,
    Reboot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QuestionKind {
    Choice,
    Switch,
    /// The whole system or one home.
    Who,
}

/// Something in this computer without which "yes" makes no sense.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Need {
    Battery,
    Intel,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
enum Answers {
    One(String),
    Several(Vec<String>),
}

/// The answers that a part of a recipe needs, by question. All of them have to fit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct When(BTreeMap<String, Answers>);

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
    /// Packages that a module pulls in, whose licence nixpkgs refuses by default.
    #[serde(default)]
    pub unfree: Vec<PackageAttr>,
    pub effect: Option<Effect>,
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
    #[serde(default, rename = "note")]
    pub notes: Vec<Note>,
    #[serde(default, rename = "step")]
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub id: String,
    pub kind: QuestionKind,
    pub text: String,
    #[serde(default)]
    pub help: String,
    #[serde(default)]
    pub default: String,
    /// Shown under "More".
    #[serde(default)]
    pub rare: bool,
    pub needs: Option<Need>,
    /// "Yes" is the default on a computer that has what the question needs.
    #[serde(default)]
    pub suggest: bool,
    #[serde(default, rename = "choice")]
    pub choices: Vec<ChoiceText>,
    #[serde(default)]
    pub when: When,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceText {
    pub value: String,
    pub text: String,
    #[serde(default)]
    pub hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    /// The first one the loaded configuration knows is used.
    pub options: Vec<String>,
    /// As typed in the app.
    pub input: String,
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
    #[serde(default)]
    pub command: String,
    /// It comes before "Review and Apply".
    #[serde(default)]
    pub before: bool,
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
    /// Whose groups change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<UserName>,
    /// Settings that stay as they are.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub kept: BTreeSet<OptionName>,
    /// Settings in the way, turned off in the same change.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub off: BTreeSet<OptionName>,
}

impl When {
    /// A question that is not asked has no answer, so nothing that depends on it fits.
    pub fn fits(&self, answers: &BTreeMap<&str, String>) -> bool {
        self.0.iter().all(|(question, wanted)| {
            answers
                .get(question.as_str())
                .is_some_and(|given| match wanted {
                    Answers::One(one) => one == given,
                    Answers::Several(several) => several.contains(given),
                })
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    #[cfg(test)]
    pub fn pairs(&self) -> impl Iterator<Item = (&str, &String)> {
        self.0.iter().flat_map(|(question, wanted)| {
            let wanted = match wanted {
                Answers::One(one) => core::slice::from_ref(one),
                Answers::Several(several) => several.as_slice(),
            };

            wanted.iter().map(move |answer| (question.as_str(), answer))
        })
    }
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
