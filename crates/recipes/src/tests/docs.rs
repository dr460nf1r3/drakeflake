//! `docs/src/recipe-list.md` is written from the recipes, so that a new one needs only its file.

use std::path::Path;
use std::{env, fs};

use crate::recipe::{Category, Recipe};
use crate::{Kind, recipes};

const UPDATE: &str = "scripts/recipe-texts.sh";
/// The width of the prose in the guide.
const COLUMNS: usize = 80;

const START: &str = "# List of recipes

What each [recipe](recipes.md) can set. Your answers decide which of these are
used. The page of a recipe in the app shows the result before you stage it.
";

/// As the app shows it.
fn category(category: Category) -> String {
    let name = serde_json::to_value(category).unwrap();
    let mut letters = name.as_str().unwrap().chars();

    letters
        .next()
        .unwrap()
        .to_uppercase()
        .chain(letters)
        .collect()
}

fn section(recipe: &Recipe) -> String {
    let kinds: Vec<&str> = recipe
        .kinds
        .iter()
        .map(|kind| match kind {
            Kind::Nixos => "NixOS",
            Kind::Darwin => "nix-darwin",
            Kind::Home => "Home Manager without NixOS",
        })
        .collect();

    let mut parts: Vec<String> = Vec::new();
    let mut add = |text: String| {
        if !parts.contains(&text) {
            parts.push(text);
        }
    };

    for setting in &recipe.settings {
        add(format!("- `{}`", setting.options[0]));
    }

    for package in &recipe.packages {
        add(format!("- The package `{}`", package.attr));
    }

    for group in &recipe.groups {
        add(format!("- The group `{}` for your user", group.name));
    }

    for input in &recipe.inputs {
        add(format!(
            "- The input `{}`, which you add first",
            input.flake
        ));
    }

    format!(
        "\n### {}\n\n{}\n\n{}\n",
        recipe.title,
        wrapped(&format!("{} For {}.", recipe.summary, kinds.join(" and "))),
        parts.join("\n")
    )
}

fn wrapped(text: &str) -> String {
    let mut lines = vec![String::new()];

    for word in text.split(' ') {
        let line = lines.last_mut().unwrap();

        if line.is_empty() {
            line.push_str(word);
        } else if line.chars().count() + 1 + word.chars().count() <= COLUMNS {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(word.to_owned());
        }
    }

    lines.join("\n")
}

#[test]
fn the_list_in_the_guide_is_current() {
    let mut parts = vec![START.to_owned()];
    let mut last = None;

    for recipe in recipes() {
        if last.replace(recipe.category) != Some(recipe.category) {
            parts.push(format!("\n## {}\n", category(recipe.category)));
        }

        parts.push(section(recipe));
    }

    let page = parts.concat();

    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/src/recipe-list.md");

    if env::var_os("DRAKEFLAKE_RECORD").is_some() {
        fs::write(&file, page).unwrap();
    } else {
        assert!(
            fs::read_to_string(&file).is_ok_and(|written| written == page),
            "{} is outdated. Run {UPDATE}",
            file.display()
        );
    }
}
