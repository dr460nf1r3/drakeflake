use drakeflake_render::render_string;
use drakeflake_state::InputMode;
use drakeflake_validate::{Editor, OptionType, ValueShape, value_shape};

use super::fill::{BATTERY, Fill, Place, holes};
use super::{Form, Wanted};
use crate::items::{items, join, separator};
use crate::recipe::Setting;
use crate::world::UNKNOWN_TYPE;

impl Form<'_> {
    /// One for each battery when the name has a place for it.
    pub(super) fn add(&mut self, setting: &Setting, fill: &Fill<'_>) {
        let names_a_battery = setting
            .options
            .iter()
            .any(|option| holes(option).any(|hole| hole == BATTERY));

        let batteries = if names_a_battery {
            fill.world.batteries().unwrap_or_default()
        } else {
            vec![""]
        };

        for battery in batteries {
            if let Some(wanted) = wanted(setting, &Fill { battery, ..*fill }) {
                self.want(wanted);
            }
        }
    }

    /// Several parts can add to the same list.
    pub(super) fn want(&mut self, wanted: Wanted) {
        let same = self.settings.iter_mut().find(|other| {
            other.known.option == wanted.known.option
                && other.mode == InputMode::Typed
                && wanted.mode == InputMode::Typed
        });

        match same.zip(separator(&wanted.known.type_name)) {
            Some((other, separator)) => {
                other.input = join(&other.input, &wanted.input, separator);
            }
            None => self.settings.push(wanted),
        }
    }
}

/// `None` without an option that this configuration knows, or without a value for a placeholder.
fn wanted(setting: &Setting, fill: &Fill<'_>) -> Option<Wanted> {
    if setting
        .on
        .as_deref()
        .is_some_and(|on| !fill.world.is_on(on))
    {
        return None;
    }

    let mut known = setting.options.iter().find_map(|option| {
        let name = fill.text(option, Place::Name)?;
        fill.world.known(&name, setting.home)
    })?;

    if known.type_name == UNKNOWN_TYPE
        && let Some(type_name) = &setting.type_name
    {
        known.type_name.clone_from(type_name);
    }

    let (input, mode) = match (&setting.input, &setting.nix) {
        (_, Some(nix)) => (fill.text(nix, Place::Nix)?, InputMode::Expression),
        (Some(input), None) if fill.names_a_secret(input) => {
            (fill.text(input, Place::Nix)?, InputMode::Expression)
        }
        (Some(input), None) => (
            as_typed(&known.type_name, fill.text(input, Place::Typed)?),
            InputMode::Typed,
        ),
        (None, None) => return None,
    };

    Some(Wanted { known, input, mode })
}

/// The app takes a value as Nix when it does not understand the type of the option.
fn as_typed(type_name: &str, input: String) -> String {
    if OptionType::from(type_name).editor != Editor::Raw {
        input
    } else if value_shape(type_name) == ValueShape::List {
        let items: Vec<String> = items(&input, '\n').into_iter().map(literal).collect();
        format!("[ {} ]", items.join(" "))
    } else {
        literal(&input)
    }
}

fn literal(text: &str) -> String {
    let is_bare = matches!(text, "true" | "false" | "null") || text.parse::<i64>().is_ok();

    if is_bare {
        text.to_owned()
    } else {
        render_string(text)
    }
}
