use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Need;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QuestionKind {
    Choice,
    Switch,
    /// The whole system or one home.
    Who,
    /// The choices are suggestions.
    Text,
    Number,
    /// One item per line.
    List,
    /// The path of a file outside of the flake, or a secret of sops-nix. Never the secret itself.
    Secret,
}

/// What a typed text has to be. Of a list, each line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Check {
    Path,
    /// The public part of an SSH key.
    SshKey,
    Domain,
    Email,
    /// Letters, digits, `-` and `_`.
    Word,
    /// Such as `02:00`.
    Time,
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
    /// Shown in an empty field, and the answer that the live test gives.
    #[serde(default)]
    pub example: String,
    pub check: Option<Check>,
    pub min: Option<i64>,
    pub max: Option<i64>,
    /// An empty text is an answer too, and drops the settings that use it.
    #[serde(default)]
    pub optional: bool,
    /// Shown under "More".
    #[serde(default)]
    pub rare: bool,
    /// What "yes" needs.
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
    pub needs: Option<Need>,
    /// The default on a computer that has this.
    pub suggest: Option<Need>,
    /// The default while this option is on.
    pub on: Option<String>,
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

impl QuestionKind {
    #[must_use = "only looks at the kind"]
    pub const fn is_typed(self) -> bool {
        matches!(self, Self::Text | Self::Number | Self::List | Self::Secret)
    }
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
