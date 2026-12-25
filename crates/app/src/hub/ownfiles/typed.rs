//! What a typed value needs to go into a file of the user. No rule evaluates, since the pages ask
//! while the user types.

use core::fmt;

use drakeflake_file::OptionState;
use drakeflake_render::OptionName;
use drakeflake_state::InputMode;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TypedOn {
    /// A host, a priority and an expression are written with the value.
    #[default]
    Page,
    /// Writes plain values of many options at once.
    Form,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Typed {
    pub name: OptionName,
    pub on: TypedOn,
    pub mode: InputMode,
    pub priority: String,
    pub host: String,
    pub specialisation: String,
    /// The value of all files together, for an option that merges them.
    pub merged: Option<String>,
    /// What a file of the user holds for the option.
    pub own: Option<OwnInput>,
    /// Why the chosen file takes no new option.
    pub closed: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct OwnInput {
    pub input: String,
    pub refusal: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Scoped,
    Managed,
    Staged,
    Held,
    NotPlain,
    Merged,
    File(String),
}

impl Typed {
    pub fn refusal(&self, state: OptionState) -> Option<Refusal> {
        let form = self.on == TypedOn::Form;

        if !self.specialisation.is_empty() || (form && !self.host.is_empty()) {
            return Some(Refusal::Scoped);
        }

        match (state, self.on) {
            (OptionState::Untouched, TypedOn::Page) => None,
            (OptionState::Untouched, TypedOn::Form) => self.refusal_in_form(),
            (OptionState::Managed, TypedOn::Page) => Some(Refusal::Managed),
            (OptionState::Set | OptionState::Reset, TypedOn::Page) => Some(Refusal::Staged),
            (OptionState::Managed | OptionState::Set | OptionState::Reset, TypedOn::Form) => {
                Some(Refusal::Held)
            }
        }
    }

    fn refusal_in_form(&self) -> Option<Refusal> {
        if self.mode == InputMode::Expression || !self.priority.is_empty() {
            return Some(Refusal::NotPlain);
        }

        let file = |reason: &String| (!reason.is_empty()).then(|| Refusal::File(reason.clone()));
        let own = self.own.as_ref();

        own.and_then(|own| file(&own.refusal))
            .or_else(|| {
                repeats_others(self.merged.as_deref(), own.map(|own| own.input.as_str()))
                    .then_some(Refusal::Merged)
            })
            .or_else(|| own.is_none().then(|| file(&self.closed)).flatten())
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Scoped => "A value for one host or a specialisation goes to the DrakeFlake file only.",
            Self::Managed => {
                "DrakeFlake manages this setting. To put it into a file of yours, use “Move to My Files…”."
            }
            Self::Staged => {
                "The setting has a staged change. Unstage it to write it to a file of yours, or save it and use “Move to My Files…”."
            }
            Self::Held => {
                "DrakeFlake manages this option or has a staged change for it. Remove that first."
            }
            Self::NotPlain => "A Nix expression or a priority goes to the DrakeFlake file only.",
            Self::Merged => "Other files add to this value. Change it on the page of the option.",
            Self::File(reason) => reason,
        })
    }
}

/// The editor starts with the merged value. A file must not get what other files add to it.
pub fn repeats_others(merged: Option<&str>, own: Option<&str>) -> bool {
    merged.is_some_and(|merged| merged != own.unwrap_or_default())
}

#[cfg(test)]
mod tests;
