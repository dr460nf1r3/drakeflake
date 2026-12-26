use core::fmt;
use std::borrow::Cow;
use std::path::{Path, PathBuf};

use drakeflake_config::{DEFAULT_DARWIN_FLAKE_PATH, DEFAULT_FLAKE_PATH};
use drakeflake_plan::find_flake_root;
use drakeflake_render::HostName;

use crate::error::{FlakeError, FlakeProblem, HostProblem};
use crate::lock::{percent_decode, query_param};

const DEFAULT_HOME_FLAKE_PATH: &str = "~/.config/home-manager";
const PATH: &str = "path:";
const GIT_FILE: &str = "git+file://";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SystemKind {
    #[default]
    NixOs,
    Darwin,
    /// Home Manager on its own, for one user of a machine it does not set up.
    Home,
}

impl SystemKind {
    #[must_use = "only returns the attribute name"]
    pub const fn attr(self) -> &'static str {
        match self {
            Self::NixOs => "nixosConfigurations",
            Self::Darwin => "darwinConfigurations",
            Self::Home => "homeConfigurations",
        }
    }

    /// What there is to build, below the configuration.
    #[must_use = "only returns the attribute"]
    pub const fn build_attr(self) -> &'static str {
        match self {
            Self::NixOs | Self::Darwin => ".config.system.build.toplevel",
            Self::Home => ".activationPackage",
        }
    }

    #[must_use = "only returns the name"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NixOs => "nixos",
            Self::Darwin => "darwin",
            Self::Home => "home",
        }
    }

    #[must_use = "only looks the name up"]
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::NixOs, Self::Darwin, Self::Home]
            .into_iter()
            .find(|kind| kind.as_str() == name)
    }

    #[must_use = "only returns this machine's kind"]
    pub const fn native() -> Self {
        if cfg!(target_os = "macos") {
            Self::Darwin
        } else {
            Self::NixOs
        }
    }

    #[must_use = "only returns the path"]
    pub const fn default_flake_path(self) -> &'static str {
        match self {
            Self::NixOs => DEFAULT_FLAKE_PATH,
            Self::Darwin => DEFAULT_DARWIN_FLAKE_PATH,
            Self::Home => DEFAULT_HOME_FLAKE_PATH,
        }
    }
}

impl fmt::Display for SystemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Target {
    pub flake: String,
    pub host: HostName,
    pub kind: SystemKind,
}

impl Target {
    pub fn config_ref(&self) -> Result<String, FlakeError> {
        validate_flake(&self.flake)?;
        validate_host(self.host.as_str())?;

        Ok(format!(
            "{}#{}.\"{}\"",
            self.flake.trim(),
            self.kind.attr(),
            self.host
        ))
    }

    #[must_use = "the path is only computed"]
    pub fn local_dir(&self) -> Option<PathBuf> {
        local_flake_dir(&self.flake)
    }
}

/// `flake` as `getFlake` takes it.
#[must_use = "the reference is only computed"]
pub fn flake_ref(flake: &str) -> String {
    let flake = expand_home(flake.trim());

    // Its query can name a branch or submodules, which the folder alone would lose.
    if flake.starts_with(GIT_FILE) {
        return flake.into_owned();
    }

    local_flake_dir(&flake).map_or_else(|| flake.into_owned(), |dir| folder_ref(&dir))
}

/// Nix takes `~` for a folder of that name.
fn expand_home(flake: &str) -> Cow<'_, str> {
    let expanded = ["", PATH, GIT_FILE].iter().find_map(|scheme| {
        let rest = flake.strip_prefix(scheme)?.strip_prefix("~/")?;
        let home = drakeflake_fs::home_dir()?;

        let home = if scheme.is_empty() {
            reference_text(&home)
        } else {
            percent_encode(&home)
        };

        Some(format!("{scheme}{home}/{rest}"))
    });

    expanded.map_or(Cow::Borrowed(flake), Cow::Owned)
}

/// A local folder as `getFlake` takes it. Nix looks for git only on its command line, so a plain
/// path here would copy the whole folder to the store, ignored files included.
#[must_use = "the reference is only computed"]
pub fn folder_ref(dir: &Path) -> String {
    let dir = canonical(dir);
    git_ref(&dir).unwrap_or_else(|| reference_text(&dir))
}

/// `getFlake` rejects symlink components.
fn canonical(dir: &Path) -> PathBuf {
    dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf())
}

/// The reference Nix itself makes of a folder in a git work tree, `None` outside of one.
fn git_ref(dir: &Path) -> Option<String> {
    let root = git_root(dir)?;
    let inside = dir.strip_prefix(root).ok()?;
    let mut query = Vec::new();

    if !inside.as_os_str().is_empty() {
        query.push(format!("dir={}", percent_encode(inside)));
    }

    if root.join(".git/shallow").exists() {
        query.push("shallow=1".to_owned());
    }

    let root = percent_encode(root);

    Some(if query.is_empty() {
        format!("git+file://{root}")
    } else {
        format!("git+file://{root}?{}", query.join("&"))
    })
}

#[must_use = "only looks for the repository"]
pub fn git_root(dir: &Path) -> Option<&Path> {
    dir.ancestors().find(|dir| dir.join(".git").exists())
}

/// Where the flake folder `dir` lies in its store copy, which holds the whole git repository.
#[must_use = "the path is only computed"]
pub fn source_prefix(dir: &Path) -> PathBuf {
    let dir = canonical(dir);

    git_root(&dir)
        .and_then(|root| dir.strip_prefix(root).ok())
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

/// The local file behind `relative`, a path in the store copy of the flake folder `dir`.
#[must_use = "the path is only computed"]
pub fn source_file(dir: &Path, relative: &Path) -> PathBuf {
    if let Ok(below) = relative.strip_prefix(source_prefix(dir)) {
        return dir.join(below);
    }

    let dir = canonical(dir);
    git_root(&dir).unwrap_or(&dir).join(relative)
}

fn percent_encode(path: &Path) -> String {
    path.as_os_str()
        .as_encoded_bytes()
        .iter()
        .map(|&byte| match byte {
            b'/' | b'-' | b'.' | b'_' | b'~' => char::from(byte).to_string(),
            _ if byte.is_ascii_alphanumeric() => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn reference_text(dir: &Path) -> String {
    dir.to_string_lossy().into_owned()
}

#[must_use = "only compares the references"]
pub fn same_flake(loaded: &str, next: &str) -> bool {
    let loaded = loaded.trim();
    let next = next.trim();
    if loaded == next {
        return true;
    }

    match (local_flake_dir(loaded), local_flake_dir(next)) {
        (Some(first), Some(second)) => {
            let first = first.canonicalize().unwrap_or(first);
            let second = second.canonicalize().unwrap_or(second);
            first == second
        }
        _ => false,
    }
}

/// A `path:` reference in a git work tree becomes the plain folder, which Nix reads through git.
/// With `path:` it copies ignored files to the store, where every user can read them.
#[must_use = "the input is not changed in place"]
pub fn normalize_flake(flake: &str) -> String {
    let flake = expand_home(flake.trim());

    let Some(dir) = local_flake_dir(&flake) else {
        return flake.into_owned();
    };

    if dir.join("flake.nix").is_file() {
        return if flake.starts_with(PATH) && git_root(&canonical(&dir)).is_some() {
            reference_text(&dir)
        } else {
            flake.into_owned()
        };
    }

    let Some(root) = find_flake_root(&dir) else {
        log::debug!("{} has no flake.nix and no enclosing flake", dir.display());
        return flake.into_owned();
    };

    log::info!(
        "{} has no flake.nix. Using the enclosing flake {}",
        dir.display(),
        root.display()
    );
    reference_text(&root)
}

#[must_use = "the path is only computed"]
pub fn local_flake_dir(flake: &str) -> Option<PathBuf> {
    let trimmed = flake.trim();
    let reference = trimmed.split('#').next().unwrap_or(trimmed);
    let path = reference
        .strip_prefix(PATH)
        .or_else(|| reference.strip_prefix(GIT_FILE))
        .unwrap_or(reference);

    let path = path.split('?').next().unwrap_or(path);

    let decoded = if path.len() == reference.len() {
        path.to_owned()
    } else {
        percent_decode(path)
    };

    let root = if decoded.starts_with('/') {
        PathBuf::from(decoded)
    } else {
        let rest = decoded.strip_prefix("~/")?;
        drakeflake_fs::home_dir()?.join(rest)
    };

    // `dir` names the folder that holds flake.nix inside the repository.
    match query_param(reference, "dir") {
        Some(dir) if Path::new(&dir).is_relative() => Some(root.join(dir)),
        _ => Some(root),
    }
}

/// The path inside the flake's store copy, `None` for a path outside the store.
#[must_use = "only reads the path"]
pub fn store_relative(file: &str) -> Option<&str> {
    file.strip_prefix("/nix/store/")
        .and_then(|rest| rest.split_once('/'))
        .map(|(_, inside)| inside)
}

pub fn validate_flake(flake: &str) -> Result<(), FlakeError> {
    let trimmed = flake.trim();

    let problem = if trimmed.is_empty() {
        FlakeProblem::Empty
    } else if trimmed.contains('#') {
        FlakeProblem::HasFragment
    } else if trimmed.starts_with('-') {
        FlakeProblem::StartsWithDash
    } else if trimmed.chars().any(char::is_control) {
        FlakeProblem::ControlCharacters
    } else if names_non_utf8_dir(trimmed) {
        FlakeProblem::NotUtf8
    } else if is_relative_local(trimmed) {
        FlakeProblem::RelativePath
    } else {
        return Ok(());
    };

    Err(FlakeError::InvalidFlake(problem))
}

fn is_relative_local(flake: &str) -> bool {
    for prefix in [PATH, GIT_FILE] {
        if let Some(path) = flake.strip_prefix(prefix) {
            let path = path.split(['?', '#']).next().unwrap_or(path);
            return !(path.starts_with('/') || path.starts_with("~/"));
        }
    }

    let path = flake.split(['?', '#']).next().unwrap_or(flake);

    if path.starts_with('/') || path.starts_with("~/") || path.contains(':') {
        return false;
    }

    if path == "." || path == ".." || path.starts_with("./") || path.starts_with("../") {
        return true;
    }

    path.contains('/')
}

fn names_non_utf8_dir(flake: &str) -> bool {
    local_flake_dir(flake).is_some_and(|dir| {
        let resolved = dir.canonicalize().ok();

        lacks_text_form(&dir, resolved.as_deref())
    })
}

fn lacks_text_form(dir: &Path, resolved: Option<&Path>) -> bool {
    dir.to_str().is_none() || resolved.is_some_and(|resolved| resolved.to_str().is_none())
}

/// Host names are interpolated into a quoted attribute, so anything odd is rejected.
pub fn validate_host(host: &str) -> Result<(), FlakeError> {
    if host.is_empty() {
        return Err(FlakeError::InvalidHost(HostProblem::Empty));
    }

    if host
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | '@'))
    {
        Ok(())
    } else {
        Err(FlakeError::InvalidHost(HostProblem::Unsupported(
            host.to_owned(),
        )))
    }
}

#[cfg(test)]
mod tests;
