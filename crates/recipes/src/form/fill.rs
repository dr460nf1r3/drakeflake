//! Puts answers and facts into the texts of a recipe.

use std::collections::BTreeMap;

use drakeflake_hardware::{GraphicsVendor, PciAddress};
use drakeflake_render::{render_attr_name, render_string};

use super::check::SOPS;
use crate::recipe::{QuestionKind, Recipe};
use crate::world::World;

pub const BATTERY: &str = "battery";
pub const USER: &str = "user";
pub const HOME: &str = "home";
pub const FLAKE: &str = "flake";
const ANSWER: &str = "answer.";

const BUSES: [(&str, GraphicsVendor); 3] = [
    ("bus.intel", GraphicsVendor::Intel),
    ("bus.amd", GraphicsVendor::Amd),
    ("bus.nvidia", GraphicsVendor::Nvidia),
];

/// Where a value goes, which decides how it is quoted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// A part of an option name.
    Name,
    /// The text that the user would type for the option.
    Typed,
    Nix,
    /// A command for a terminal.
    Shell,
}

/// A piece of a text of a recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece<'a> {
    Plain(&'a str),
    Hole(&'a str),
}

enum Value {
    Text(String),
    Number(String),
    Lines(String),
    Secret(String),
}

#[derive(Clone, Copy)]
pub struct Fill<'a> {
    pub recipe: &'a Recipe,
    pub world: &'a World<'a>,
    pub answers: &'a BTreeMap<&'a str, String>,
    /// The login name and the home folder.
    pub person: (Option<&'a str>, Option<&'a str>),
    pub battery: &'a str,
}

impl<'a> Fill<'a> {
    pub fn new(
        recipe: &'a Recipe,
        world: &'a World<'a>,
        answers: &'a BTreeMap<&'a str, String>,
        (user, home): &'a (Option<String>, Option<String>),
    ) -> Self {
        Self {
            recipe,
            world,
            answers,
            person: (user.as_deref(), home.as_deref()),
            battery: "",
        }
    }

    /// `None` when something in the text has no value, such as an empty answer.
    pub fn text(&self, text: &str, place: Place) -> Option<String> {
        pieces(text)
            .into_iter()
            .map(|piece| match piece {
                Piece::Plain(plain) => Some(plain.to_owned()),
                // sops-nix writes the file of a secret, so a command has nothing to do with it.
                Piece::Hole(name) => self
                    .value(name)
                    .filter(|value| place != Place::Shell || !matches!(value, Value::Secret(_)))
                    .map(|value| written(value, place)),
            })
            .collect()
    }

    /// Only an expression can name a secret of sops-nix.
    pub fn names_a_secret(&self, text: &str) -> bool {
        holes(text).any(|hole| matches!(self.value(hole), Some(Value::Secret(_))))
    }

    fn value(&self, hole: &str) -> Option<Value> {
        if let Some(id) = answer_in(hole) {
            return self.answer(id);
        }

        let text = match hole {
            BATTERY => self.battery.to_owned(),
            USER => self.person.0?.to_owned(),
            HOME => self.person.1?.to_owned(),
            FLAKE => self.world.flake?.to_owned(),
            bus => self.bus(bus)?,
        };

        Some(Value::Text(text))
    }

    fn answer(&self, id: &str) -> Option<Value> {
        let question = self
            .recipe
            .questions
            .iter()
            .find(|question| question.id == id)?;

        let answer = self
            .answers
            .get(id)
            .filter(|answer| !answer.is_empty())?
            .clone();

        Some(match question.kind {
            QuestionKind::Number => Value::Number(answer),
            QuestionKind::List => Value::Lines(answer),
            QuestionKind::Secret => answer.strip_prefix(SOPS).map_or_else(
                || Value::Text(answer.clone()),
                |name| Value::Secret(name.to_owned()),
            ),
            QuestionKind::Choice
            | QuestionKind::Switch
            | QuestionKind::Who
            | QuestionKind::Text => Value::Text(answer),
        })
    }

    /// The first chip of a vendor as the module of NVIDIA wants it, with decimal numbers.
    fn bus(&self, hole: &str) -> Option<String> {
        let (_, vendor) = BUSES.iter().find(|(bus, _)| *bus == hole)?;

        let PciAddress {
            domain,
            bus,
            device,
            function,
        } = self
            .world
            .facts?
            .graphics()
            .find(|chip| chip.graphics_vendor() == Some(*vendor))?
            .address;

        Some(format!("PCI:{bus}@{domain}:{device}:{function}"))
    }
}

/// Other braces are part of the text, as in a Nix set.
pub fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut parts = text.split('{');
    let mut found = vec![Piece::Plain(parts.next().unwrap_or_default())];

    for part in parts {
        let hole = part.split_once('}').filter(|(name, _)| is_hole(name));

        found.extend(match hole {
            Some((name, rest)) => [Piece::Hole(name), Piece::Plain(rest)],
            None => [Piece::Plain("{"), Piece::Plain(part)],
        });
    }

    found
}

pub fn holes(text: &str) -> impl Iterator<Item = &str> {
    pieces(text).into_iter().filter_map(|piece| match piece {
        Piece::Hole(name) => Some(name),
        Piece::Plain(_) => None,
    })
}

pub fn answer_in(hole: &str) -> Option<&str> {
    hole.strip_prefix(ANSWER)
}

/// Settings of one user need to know whose they are.
pub fn names_a_user(text: &str) -> bool {
    holes(text).any(|hole| matches!(hole, USER | HOME))
}

fn is_hole(name: &str) -> bool {
    matches!(name, BATTERY | USER | HOME | FLAKE)
        || BUSES.iter().any(|(bus, _)| *bus == name)
        || answer_in(name).is_some()
}

fn written(value: Value, place: Place) -> String {
    match (value, place) {
        (Value::Number(text), _) | (Value::Text(text) | Value::Lines(text), Place::Typed) => text,
        (Value::Text(text) | Value::Lines(text), Place::Name) => render_attr_name(&text),
        (Value::Text(text), Place::Nix) => render_string(&text),
        (Value::Lines(text), Place::Nix) => {
            let items: Vec<String> = text.lines().map(render_string).collect();
            format!("[ {} ]", items.join(" "))
        }
        (Value::Text(text) | Value::Lines(text), Place::Shell) => {
            let words: Vec<String> = text.lines().map(shell_word).collect();
            words.join(" ")
        }
        (Value::Secret(name), _) => {
            format!("config.sops.secrets.{}.path", render_attr_name(&name))
        }
    }
}

fn shell_word(text: &str) -> String {
    let is_plain = |ch: char| ch.is_ascii_alphanumeric() || "/._-@:,=+".contains(ch);

    if text.chars().all(is_plain) {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests;
