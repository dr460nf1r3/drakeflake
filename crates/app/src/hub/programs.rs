#[cfg(test)]
mod tests;

use core::fmt;
use std::path::{Path, PathBuf};
use std::{fs, io};

pub const NIX_STORE: &str = "/nix/store";

const BUILD: Build = if cfg!(debug_assertions) {
    Build::Debug
} else {
    Build::Release
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Build {
    Debug,
    Release,
}

#[derive(Debug)]
pub enum ProgramError {
    NoCache(drakeflake_fs::DirsError),
    BuildDir { dir: PathBuf, source: io::Error },
    NotInstalled(String),
    Unresolvable { path: PathBuf, source: io::Error },
    NotInStore(PathBuf),
}

impl fmt::Display for ProgramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCache(error) => error.fmt(f),
            Self::BuildDir { dir, source } => write!(
                f,
                "Cannot create the build folder {}: {source}",
                dir.display()
            ),
            Self::NotInstalled(name) => write!(f, "{name} is not installed."),
            Self::Unresolvable { path, source } => {
                write!(f, "Cannot resolve {}: {source}", path.display())
            }
            Self::NotInStore(path) => write!(
                f,
                "Not running {} as root: it is not in the Nix store.",
                path.display()
            ),
        }
    }
}

impl core::error::Error for ProgramError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NoCache(error) => Some(error),
            Self::BuildDir { source, dir: _ } | Self::Unresolvable { source, path: _ } => {
                Some(source)
            }
            Self::NotInstalled(_) | Self::NotInStore(_) => None,
        }
    }
}

pub(super) fn build_dir() -> Result<PathBuf, ProgramError> {
    build_dir_in(&drakeflake_fs::cache_dir().map_err(ProgramError::NoCache)?)
}

fn build_dir_in(cache: &Path) -> Result<PathBuf, ProgramError> {
    let dir = cache.join("build");

    fs::create_dir_all(&dir).map_err(|source| ProgramError::BuildDir {
        dir: dir.clone(),
        source,
    })?;
    Ok(dir)
}

pub fn helper_path() -> Option<PathBuf> {
    let exe = std::env::current_exe()
        .inspect_err(|err| log::warn!("cannot find the running program: {err}"))
        .ok();

    pick_helper(
        std::env::var_os("DRAKEFLAKE_HELPER").map(PathBuf::from),
        exe.as_deref().and_then(Path::parent),
        BUILD,
    )
}

fn pick_helper(
    overridden: Option<PathBuf>,
    exe_dir: Option<&Path>,
    build: Build,
) -> Option<PathBuf> {
    match (overridden, build) {
        (Some(path), Build::Debug) => {
            let usable = path.is_absolute() && path.is_file();
            if !usable {
                log::warn!(
                    "DRAKEFLAKE_HELPER={} is not an absolute path to a file, ignored",
                    path.display()
                );
            }

            return usable.then_some(path);
        }
        (Some(path), Build::Release) => log::warn!(
            "DRAKEFLAKE_HELPER={} is ignored, release builds run only the packaged helper as root",
            path.display()
        ),
        (None, _) => {}
    }

    let dir = exe_dir?;
    let found = [
        dir.join("../libexec/drakeflake-helper"),
        dir.join("drakeflake-helper"),
    ]
    .into_iter()
    .find(|candidate| candidate.is_file())?;

    match build {
        Build::Debug => Some(found.canonicalize().unwrap_or(found)),
        Build::Release => in_store(&found)
            .inspect_err(|error| log::warn!("{error}"))
            .ok(),
    }
}

pub fn find_program(name: &str) -> Option<PathBuf> {
    drakeflake_fs::find_in_path(&std::env::var_os("PATH")?, name)
}

pub fn find_root_program(name: &str) -> Result<PathBuf, ProgramError> {
    let found = find_program(name).ok_or_else(|| ProgramError::NotInstalled(name.to_owned()))?;
    let resolved = in_store(&found)?;
    Ok(under_its_name(&found, Path::new(NIX_STORE)).unwrap_or(resolved))
}

/// `nix-env` is a link to `nix`, which picks its command by the name it is started with.
fn under_its_name(found: &Path, store: &Path) -> Option<PathBuf> {
    let dir = found.parent()?.canonicalize().ok()?;
    dir.starts_with(store)
        .then(|| found.file_name().map(|name| dir.join(name)))?
}

pub fn in_store(path: &Path) -> Result<PathBuf, ProgramError> {
    let resolved = path
        .canonicalize()
        .map_err(|source| ProgramError::Unresolvable {
            path: path.to_path_buf(),
            source,
        })?;

    if resolved.starts_with(NIX_STORE) {
        Ok(resolved)
    } else {
        Err(ProgramError::NotInStore(resolved))
    }
}
