use drakeflake_file::{ManagedOptionExt as _, OptionState};
use drakeflake_render::{OptionName, render_value};
use drakeflake_state::ManagedOption;
use drakeflake_validate::{OptionType, ValueShape, items_of, parse_input};
use serde::Deserialize;
use serde_json::{Value, json};

use super::ChangeModel;
use super::json::specialisation;

/// What the page knows about the option.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct About {
    #[serde(rename = "type")]
    type_name: String,
    priority: String,
    /// The evaluated value of all definitions together, as its editor shows it.
    current: Option<String>,
    /// The source text of the default.
    default: Option<String>,
    /// A file of the user sets the option.
    defined: bool,
}

impl About {
    fn typed(&self) -> ManagedOption {
        ManagedOption {
            priority: self.priority.parse().ok(),
            ..ManagedOption::typed(self.type_name.as_str(), "")
        }
    }

    /// A definition hides the default, so only the items of other definitions stay beside a new one.
    /// A default that cannot be compared counts as the current value, since its items would be lost.
    fn is_default(&self, ty: &OptionType) -> bool {
        if self.defined {
            return false;
        }

        let rendered = self
            .current
            .as_deref()
            .and_then(|current| parse_input(ty, current).ok())
            .map(|value| render_value(&value));

        let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");

        match (&self.default, rendered) {
            (Some(default), Some(current)) => {
                !is_literal(default) || words(default) == words(&current)
            }
            (None, _) => false,
            (Some(_), None) => true,
        }
    }
}

impl ChangeModel {
    pub(super) fn start_of(&self, name: &OptionName, scope: &str, about: Value) -> Value {
        let about = About::deserialize(about).unwrap_or_else(|error| {
            log::warn!("cannot read what the page knows of {name}: {error}");
            About::default()
        });

        let scope = specialisation(scope).unwrap_or_default();
        let (changes, managed) = (
            self.changes.of(scope.as_ref()),
            self.managed.of(scope.as_ref()),
        );

        let own = match changes.option_state(name, managed) {
            OptionState::Set | OptionState::Managed => changes.current_option(name, managed),
            OptionState::Reset | OptionState::Untouched => None,
        };

        let ty = OptionType::from(about.type_name.as_str());
        let typed = about.typed();
        let current = about.current.as_deref().unwrap_or_default();
        let adding = typed.adds();

        // A specialisation inherits what is saved for the configuration, so nothing of it is its own.
        let saved = managed.options.get(name).filter(|_| scope.is_none());
        let hides = saved.is_some_and(|saved| !saved.adds());
        let default = saved.is_none() && about.is_default(&ty);

        let others = if typed.shape() != ValueShape::List || hides || default {
            Vec::new()
        } else {
            without(
                items_of(&ty, current),
                saved.map_or_else(Vec::new, |saved| items_of(&ty, &saved.input)),
            )
        };

        let text = match own {
            Some(own) if !adding && own.adds() && typed.shape() == ValueShape::List => others
                .iter()
                .copied()
                .chain(items_of(&ty, &own.input))
                .collect::<Vec<_>>()
                .join(ty.separator()),
            Some(own) => own.input.clone(),
            None if adding && !default => String::new(),
            None => current.to_owned(),
        };

        json!({
            "text": text,
            "adds": adding,
            "others": others,
            "fromDefault": adding && default && own.is_none() && !current.is_empty(),
            "byWords": ty.separator() == " ",
        })
    }
}

/// Whether a default needs no evaluation to be compared.
fn is_literal(default: &str) -> bool {
    let code: String = default.split('"').step_by(2).collect::<Vec<_>>().join(" ");

    code.split(|ch: char| !ch.is_alphanumeric() && ch != '_')
        .filter(|word| !word.is_empty())
        .all(|word| {
            matches!(word, "true" | "false" | "null") || word.chars().all(|ch| ch.is_ascii_digit())
        })
}

/// The last ones go first, since the generated file is one definition among others.
fn without<'a>(mut items: Vec<&'a str>, gone: Vec<&str>) -> Vec<&'a str> {
    for item in gone {
        if let Some(found) = items.iter().rposition(|each| *each == item) {
            items.remove(found);
        }
    }

    items
}
