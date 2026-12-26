//! Recipes: a few questions about a goal, and the settings that reach it. Nothing here runs a
//! program or changes a file of the user.

mod form;
mod items;
mod memory;
mod outcome;
mod recipe;
#[cfg(test)]
mod tests;
mod world;

use std::sync::LazyLock;

pub use form::{Asked, Choice, Form, Missing, Problem, Todo, Wanted, reads};
pub use memory::{Memory, Record, Used, UsedPackage};
pub use outcome::{Bundle, Config, Conflict, Outcome, PackageMove, Row, RowKind, RowState};
pub use recipe::{
    Category, Choices, Effect, Input, Kind, Need, Question, QuestionKind, Recipe, Step,
};
use recipe::{Group, Groups, parse, parse_groups};
pub use world::World;

// `FILES`, with the text of each recipe in `data`.
include!(concat!(env!("OUT_DIR"), "/files.rs"));

const CONFLICTS: &str = include_str!("../data/conflicts.toml");

static RECIPES: LazyLock<Vec<Recipe>> = LazyLock::new(|| {
    let mut recipes: Vec<Recipe> = FILES
        .iter()
        .filter_map(|(name, text)| {
            parse(text)
                .inspect_err(|error| log::error!("the recipe {name} cannot be read: {error}"))
                .ok()
        })
        .collect();

    recipes.sort_by(|one, other| (one.category, &one.title).cmp(&(other.category, &other.title)));

    recipes
});
static GROUPS: LazyLock<Vec<Group>> = LazyLock::new(|| {
    parse_groups(CONFLICTS)
        .inspect_err(|error| log::error!("the conflicts of recipes cannot be read: {error}"))
        .map(|groups: Groups| groups.group)
        .unwrap_or_default()
});

/// By category, and by title within one.
#[must_use = "only reads the recipes"]
pub fn recipes() -> &'static [Recipe] {
    &RECIPES
}

#[must_use = "only looks the recipe up"]
pub fn recipe(id: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|recipe| recipe.id == id)
}
