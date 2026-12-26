//! Evaluates what every recipe sets, with each of its answers, in the flakes of `tests/fixtures`.
//!
//! `scripts/recipe-check.sh` runs it, for all recipes or for the ones that it is given.

mod cases;
mod flakes;

use core::sync::atomic::{AtomicUsize, Ordering};
use std::path::Path;
use std::sync::Mutex;
use std::{env, fs, thread};

use cases::{Case, cases};
use drakeflake_config::{LayoutConfig, LayoutMode};
use drakeflake_file::{ManagedStateExt as _, ModuleKind};
use flakes::{Base, drv_path};

use crate::{GROUPS, Kind, Recipe, recipes};

/// Each evaluation of a system takes about two gigabytes.
const JOBS: usize = 4;

fn chosen() -> Vec<&'static Recipe> {
    let names = env::var("DRAKEFLAKE_RECIPES").unwrap_or_default();
    let names: Vec<&str> = names.split_whitespace().collect();

    for name in &names {
        assert!(crate::recipe(name).is_some(), "there is no recipe {name}");
    }

    recipes()
        .iter()
        .filter(|recipe| names.is_empty() || names.contains(&&*recipe.id))
        .collect()
}

#[test]
#[ignore = "evaluates the test flakes, which takes minutes"]
fn every_answer_makes_a_system() {
    let dir = tempfile::tempdir().unwrap();
    let mut problems = Vec::new();
    let mut work: Vec<(Base, Vec<Case>)> = Vec::new();

    for kind in [Kind::Nixos, Kind::Darwin, Kind::Home] {
        let (plain, with_inputs): (Vec<_>, Vec<_>) = chosen()
            .into_iter()
            .filter(|recipe| recipe.kinds.contains(&kind))
            .partition(|recipe| recipe.inputs.is_empty());

        let groups = core::iter::once(plain).chain(with_inputs.into_iter().map(|one| vec![one]));

        for (number, recipes) in groups
            .enumerate()
            .filter(|(_, recipes)| !recipes.is_empty())
        {
            let folder = dir.path().join(format!("{}-{number}", kind.name()));
            let base = Base::new(kind, &recipes, &folder);

            if kind == Kind::Nixos {
                problems.extend(unknown_rivals(&base, &recipes));
            }

            let all = recipes
                .iter()
                .flat_map(|recipe| cases(recipe, &base, &mut problems))
                .collect();

            work.push((base, all));
        }
    }

    let all: Vec<(&Base, &Case)> = work
        .iter()
        .flat_map(|(base, cases)| cases.iter().map(move |case| (base, case)))
        .collect();

    eprintln!("{} ways to answer", all.len());

    let next = AtomicUsize::new(0);
    let failed = Mutex::new(problems);

    thread::scope(|scope| {
        for _ in 0..JOBS {
            scope.spawn(|| {
                while let Some((base, case)) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
                    match evaluate(base, case, dir.path()) {
                        Ok(()) => eprintln!("ok   {}", case.name),
                        Err(error) => {
                            eprintln!("FAIL {}", case.name);
                            failed
                                .lock()
                                .unwrap()
                                .push(format!("{}\n{error}", case.name));
                        }
                    }
                }
            });
        }
    });

    let failed = failed.into_inner().unwrap();
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

/// An option in the way that no longer exists would never be found.
fn unknown_rivals(base: &Base, recipes: &[&Recipe]) -> Vec<String> {
    let world = base.world(None);

    // From a flake that the fixture does not have, and from a newer nixpkgs.
    let shared = GROUPS
        .iter()
        .flat_map(|group| &group.options)
        .filter(|option| {
            !option.as_str().starts_with("boot.lanzaboote.")
                && *option != "services.desktopManager.cinnamon.enable"
        });

    let own = recipes
        .iter()
        .flat_map(|recipe| &recipe.excludes)
        .map(|exclude| &exclude.option);

    shared
        .chain(own)
        .filter(|option| world.known(option.as_str(), false).is_none())
        .map(|option| format!("there is no option {option} to rule out"))
        .collect()
}

fn evaluate(base: &Base, case: &Case, dir: &Path) -> Result<(), String> {
    let single = LayoutConfig {
        mode: LayoutMode::Single,
        rules: Vec::new(),
    };

    let kind = match base.kind() {
        Kind::Nixos | Kind::Darwin => ModuleKind::System,
        Kind::Home => ModuleKind::Home,
    };

    let text = case
        .state
        .render_module(&single, None, kind)
        .map_err(|errors| format!("{errors:?}"))?
        .entry;

    let name = case
        .name
        .replace(|ch: char| !ch.is_ascii_alphanumeric(), "_");

    let file = dir.join(format!("{name}-{}.nix", base.kind().name()));

    fs::write(&file, &text).unwrap();

    drv_path(base, case, &file).map_err(|error| format!("{error}\n{text}"))
}
