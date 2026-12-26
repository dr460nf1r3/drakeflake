//! Recipes: a few questions about a goal, and the settings that reach it. Nothing here runs a
//! program or changes a file of the user.

mod form;
mod memory;
mod outcome;
mod recipe;
#[cfg(test)]
mod tests;
mod world;

use std::sync::LazyLock;

pub use form::{Asked, Choice, Form, Missing, reads};
pub use memory::{Memory, Record, Used, UsedPackage};
pub use outcome::{Bundle, Config, Conflict, Outcome, PackageMove, Row, RowKind, RowState};
pub use recipe::{Category, Choices, Effect, Kind, Question, QuestionKind, Recipe, Step};
use recipe::{Group, Groups, parse, parse_groups};
pub use world::World;

const FILES: [&str; 3] = [
    include_str!("../data/steam.toml"),
    include_str!("../data/battery.toml"),
    include_str!("../data/flathub.toml"),
];
const CONFLICTS: &str = include_str!("../data/conflicts.toml");

static RECIPES: LazyLock<Vec<Recipe>> = LazyLock::new(|| {
    FILES
        .into_iter()
        .filter_map(|text| {
            parse(text)
                .inspect_err(|error| log::error!("a recipe cannot be read: {error}"))
                .ok()
        })
        .collect()
});
static GROUPS: LazyLock<Vec<Group>> = LazyLock::new(|| {
    parse_groups(CONFLICTS)
        .inspect_err(|error| log::error!("the conflicts of recipes cannot be read: {error}"))
        .map(|groups: Groups| groups.group)
        .unwrap_or_default()
});

#[must_use = "only reads the recipes"]
pub fn recipes() -> &'static [Recipe] {
    &RECIPES
}

#[must_use = "only looks the recipe up"]
pub fn recipe(id: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|recipe| recipe.id == id)
}
