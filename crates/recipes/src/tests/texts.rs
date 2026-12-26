//! `lupdate` reads scripts only, so each recipe has one that holds its texts.

use std::path::{Path, PathBuf};
use std::{env, fs};

use crate::recipe::Recipe;
use crate::{GROUPS, recipes};

const UPDATE: &str = "scripts/recipe-texts.sh";

fn texts(recipe: &Recipe) -> Vec<&str> {
    let questions = recipe.questions.iter().flat_map(|question| {
        let choices = question
            .choices
            .iter()
            .flat_map(|choice| [&*choice.text, &*choice.hint]);

        [&*question.text, &*question.help]
            .into_iter()
            .chain(choices)
    });

    [&*recipe.title, &*recipe.summary]
        .into_iter()
        .chain(questions)
        .chain(recipe.notes.iter().map(|note| &*note.text))
        .chain(recipe.refusals.iter().map(|refusal| &*refusal.text))
        .chain(recipe.steps.iter().map(|step| &*step.text))
        .collect()
}

fn script<'a>(source: &str, texts: impl IntoIterator<Item = &'a str>) -> String {
    let mut seen: Vec<&str> = Vec::new();

    for text in texts {
        if !text.is_empty() && !seen.contains(&text) {
            seen.push(text);
        }
    }

    let lines: Vec<String> = seen
        .iter()
        .map(|text| format!("QT_TRANSLATE_NOOP(\"Recipes\", \"{text}\")"))
        .collect();

    // On one line, as qmlformat wants it.
    format!(
        ".pragma library\n\n// Written by {UPDATE} from {source}.\nconst texts = [{}];\n",
        lines.join(", ")
    )
}

fn scripts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/qml/pages/recipes/texts")
}

fn check(name: &str, script: &str) {
    let file = scripts().join(format!("{name}.js"));

    if env::var_os("DRAKEFLAKE_RECORD").is_some() {
        fs::write(&file, script).unwrap();
    } else {
        assert!(
            fs::read_to_string(&file).is_ok_and(|written| written == script),
            "{} is outdated. Run {UPDATE}",
            file.display()
        );
    }
}

#[test]
fn the_texts_for_translators_are_current() {
    for recipe in recipes() {
        let source = format!("crates/recipes/data/{}.toml", recipe.id);
        check(&recipe.id, &script(&source, texts(recipe)));
    }

    let titles = GROUPS.iter().map(|group| group.title.as_str());
    check(
        "conflicts",
        &script("crates/recipes/data/conflicts.toml", titles),
    );
}

#[test]
fn no_script_is_left_over() {
    for entry in fs::read_dir(scripts()).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        let id = name.strip_suffix(".js").unwrap();

        assert!(id == "conflicts" || crate::recipe(id).is_some(), "{name}");
    }
}

#[test]
fn the_texts_are_plain() {
    for text in recipes().iter().flat_map(texts) {
        assert!(
            !text.contains([';', '\\', '"', '<', '%', '{', '`']),
            "{text}"
        );
    }
}
