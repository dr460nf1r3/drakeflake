#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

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

impl std::error::Error for ProgramError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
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
    use std::os::unix::fs::PermissionsExt as _;

    let paths = std::env::var_os("PATH")?;

    std::env::split_paths(&paths)
        .map(|dir| dir.join(name))
        .find(|candidate| {
            fs::metadata(candidate)
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        })
}

pub fn find_root_program(name: &str) -> Result<PathBuf, ProgramError> {
    let found = find_program(name).ok_or_else(|| ProgramError::NotInstalled(name.to_owned()))?;
    in_store(&found)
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
