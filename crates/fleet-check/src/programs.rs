use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use drakeflake_config::{Fleet, ProgramSource};
use drakeflake_evaluate::FleetProblem;
use drakeflake_flake::{FlakeError, Nix};
use drakeflake_fleet::{COLMENA_ENV, Colmena, NIXOS_ANYWHERE_ENV, Version};

/// Per flake folder and program name. Kept until the hive is read again, since a build can take minutes.
static BUILDS: Mutex<BTreeMap<(PathBuf, &'static str), Known>> = Mutex::new(BTreeMap::new());
/// Read once per binary behind the links, since an update moves the link to another binary.
static VERSIONS: Mutex<BTreeMap<PathBuf, Version>> = Mutex::new(BTreeMap::new());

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

/// `None` for a flake without the input.
pub type Built = Result<Option<PathBuf>, FlakeError>;
type AroundBuild<'a> = Box<dyn Fn(&str, &Path, &dyn Fn() -> Built) -> Built + 'a>;
type Env<'a> = Box<dyn Fn(&str) -> Option<OsString> + 'a>;

/// colmena and nixos-anywhere from where the settings say. `DRAKEFLAKE_COLMENA` and
/// `DRAKEFLAKE_NIXOS_ANYWHERE` come first, and `PATH` is the last resort.
pub struct Programs<'a> {
    nix: &'a Nix,
    colmena: ProgramSource,
    nixos_anywhere: ProgramSource,
    around_build: AroundBuild<'a>,
    env: Env<'a>,
}

#[derive(Debug)]
pub struct Supported {
    pub colmena: Colmena,
    pub version: Version,
}

struct Known {
    declared: Declared,
    program: Option<PathBuf>,
}

/// The files that decide which input a flake has.
#[derive(PartialEq, Eq)]
struct Declared([Option<Vec<u8>>; 2]);

/// A program that can come from the flake's input of the same name.
struct Program {
    name: &'static str,
    env: &'static str,
    build: fn(&Nix, &Path) -> Built,
}

impl Declared {
    fn read(flake_dir: &Path) -> Self {
        Self(["flake.nix", "flake.lock"].map(|file| std::fs::read(flake_dir.join(file)).ok()))
    }
}

impl<'a> Programs<'a> {
    #[must_use = "nothing is looked up yet"]
    pub fn new(nix: &'a Nix, settings: &Fleet) -> Self {
        Self {
            nix,
            colmena: settings.colmena_source,
            nixos_anywhere: settings.nixos_anywhere_source,
            around_build: Box::new(|_, _, build| build()),
            env: Box::new(|name| std::env::var_os(name)),
        }
    }

    /// Calls `around` with the program's name, the flake folder and the build, only when an input
    /// has to be built.
    #[must_use = "nothing is looked up yet"]
    pub fn around_build(
        mut self,
        around: impl Fn(&str, &Path, &dyn Fn() -> Built) -> Built + 'a,
    ) -> Self {
        self.around_build = Box::new(around);
        self
    }

    /// Reads the overrides and `PATH` from `env` in place of the environment, as tests do.
    #[must_use = "nothing is looked up yet"]
    pub fn with_env(mut self, env: impl Fn(&str) -> Option<OsString> + 'a) -> Self {
        self.env = Box::new(env);
        self
    }

    /// A colmena that is new enough for DrakeFlake.
    pub fn colmena(&self, flake_dir: &Path) -> Result<Supported, FleetProblem> {
        let program = self
            .locate(&COLMENA, self.colmena, flake_dir)?
            .ok_or(FleetProblem::Missing)?;

        let binary = real_path(&program);
        let colmena = Colmena::new(program);
        let known = lock(&VERSIONS).get(&binary).cloned();

        let version = if let Some(version) = known {
            version
        } else {
            let version = drakeflake_evaluate::supported_version(&colmena, self.nix.context())?;
            lock(&VERSIONS).insert(binary, version.clone());
            version
        };

        Ok(Supported { colmena, version })
    }

    /// `None` when no nixos-anywhere can be found.
    pub fn nixos_anywhere(&self, flake_dir: &Path) -> Result<Option<PathBuf>, FleetProblem> {
        self.locate(&NIXOS_ANYWHERE, self.nixos_anywhere, flake_dir)
    }

    fn locate(
        &self,
        program: &Program,
        source: ProgramSource,
        flake_dir: &Path,
    ) -> Result<Option<PathBuf>, FleetProblem> {
        let overridden = (self.env)(program.env).filter(|path| !path.is_empty());

        if let Some(path) = overridden {
            return Ok(Some(PathBuf::from(path)));
        }

        let from_input = match source {
            ProgramSource::Path => None,
            ProgramSource::FlakeInput => self
                .flake_input(program, flake_dir)
                .map_err(FleetProblem::InputBuild)?,
        };

        Ok(from_input.or_else(|| drakeflake_fs::find_in_path(&(self.env)("PATH")?, program.name)))
    }

    fn flake_input(&self, program: &Program, flake_dir: &Path) -> Built {
        let key = (real_path(flake_dir), program.name);
        let declared = Declared::read(flake_dir);

        // The build has no GC root, so a store cleanup can delete the program.
        if let Some(known) = lock(&BUILDS).get(&key).filter(|known| {
            known.declared == declared && known.program.as_ref().is_none_or(|path| path.exists())
        }) {
            return Ok(known.program.clone());
        }

        let built = (self.around_build)(program.name, flake_dir, &|| {
            (program.build)(self.nix, flake_dir)
        })?;

        lock(&BUILDS).insert(
            key,
            Known {
                declared,
                program: built.clone(),
            },
        );

        Ok(built)
    }
}

/// The user can have added or updated an input since its program was built.
pub fn forget_builds(flake_dir: &Path) {
    let flake_dir = real_path(flake_dir);
    lock(&BUILDS).retain(|(built_for, _), _| *built_for != flake_dir);
}

/// The path itself where it cannot be resolved.
fn real_path(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
