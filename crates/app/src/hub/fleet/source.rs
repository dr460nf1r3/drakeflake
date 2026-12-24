use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use drakeflake_config::ProgramSource;
use drakeflake_flake::{FlakeError, Nix};
use drakeflake_fleet::{COLMENA_ENV, Colmena, NIXOS_ANYWHERE_ENV};

use super::FleetProblem;
use crate::hub::console::Console;
use crate::hub::{find_program, lock};

/// Per flake folder and program name. Kept until the hive is read again, since a build can take minutes.
static BUILT: Mutex<BTreeMap<(PathBuf, &'static str), Built>> = Mutex::new(BTreeMap::new());

const COLMENA: Program = Program {
    name: "colmena",
    env: COLMENA_ENV,
    build: drakeflake_flake::colmena_from_input,
};

const NIXOS_ANYWHERE: Program = Program {
    name: "nixos-anywhere",
    env: NIXOS_ANYWHERE_ENV,
    build: drakeflake_flake::nixos_anywhere_from_input,
};

struct Built {
    declared: Declared,
    /// `None` for a flake without the input.
    program: Option<PathBuf>,
}

/// The files that decide which input a flake has.
#[derive(PartialEq, Eq)]
struct Declared([Option<Vec<u8>>; 2]);

/// A program that can come from the flake's input of the same name.
struct Program {
    name: &'static str,
    env: &'static str,
    build: fn(&Nix, &Path) -> Result<Option<PathBuf>, FlakeError>,
}

impl Declared {
    fn read(flake_dir: &Path) -> Self {
        Self(["flake.nix", "flake.lock"].map(|file| std::fs::read(flake_dir.join(file)).ok()))
    }
}

/// `DRAKEFLAKE_COLMENA` first, then the setting. `Ok(None)` means no colmena can be found.
pub fn locate_colmena(
    nix: &Nix,
    console: &Console,
    flake_dir: &Path,
    source: ProgramSource,
) -> Result<Option<Colmena>, FleetProblem> {
    Ok(locate(nix, console, flake_dir, &COLMENA, source)?.map(Colmena::new))
}

/// `DRAKEFLAKE_NIXOS_ANYWHERE` first, then the setting. `Ok(None)` means none can be found.
pub fn locate_nixos_anywhere(
    nix: &Nix,
    console: &Console,
    flake_dir: &Path,
    source: ProgramSource,
) -> Result<Option<PathBuf>, FleetProblem> {
    locate(nix, console, flake_dir, &NIXOS_ANYWHERE, source)
}

fn locate(
    nix: &Nix,
    console: &Console,
    flake_dir: &Path,
    program: &Program,
    source: ProgramSource,
) -> Result<Option<PathBuf>, FleetProblem> {
    let overridden = std::env::var_os(program.env)
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty());

    if overridden.is_some() {
        return Ok(overridden);
    }

    let from_input = match source {
        ProgramSource::Path => None,
        ProgramSource::FlakeInput => flake_input(nix, console, flake_dir, program)?,
    };

    Ok(from_input.or_else(|| find_program(program.name)))
}

/// The user can have added or updated an input since its program was built.
pub fn forget_inputs(flake_dir: &Path) {
    let flake_dir = real_path(flake_dir);
    lock(&BUILT).retain(|(built_for, _), _| *built_for != flake_dir);
}

/// The path itself where it cannot be resolved.
pub fn real_path(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn flake_input(
    nix: &Nix,
    console: &Console,
    flake_dir: &Path,
    program: &Program,
) -> Result<Option<PathBuf>, FleetProblem> {
    let key = (real_path(flake_dir), program.name);

    let declared = Declared::read(flake_dir);

    // The build has no GC root, so a store cleanup can delete the program.
    if let Some(known) = lock(&BUILT).get(&key).filter(|known| {
        known.declared == declared && known.program.as_ref().is_none_or(|path| path.exists())
    }) {
        return Ok(known.program.clone());
    }

    let name = program.name;
    let built = {
        let _activity = console.activity(
            "fleet-input",
            format!("Building {name} from the flake input…"),
        );

        console.log(format!(
            "Building the {name} input of {} with nix build. This can take some minutes.",
            flake_dir.display()
        ));

        (program.build)(nix, flake_dir).map_err(FleetProblem::InputBuild)?
    };

    if built.is_none() {
        console.log(format!(
            "The flake has no {name} input. Using {name} from PATH."
        ));
    }

    lock(&BUILT).insert(
        key,
        Built {
            declared,
            program: built.clone(),
        },
    );

    Ok(built)
}

#[cfg(test)]
mod tests;
