use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::generations::{generation_number, in_profiles};

const DIRENV: [&str; 2] = ["/.direnv/", "/direnv/layouts/"];

/// Folders of the app whose links Nix lists among the others.
#[derive(Debug, Clone)]
pub struct Places {
    /// `None` without a cache folder.
    pub tried: Option<PathBuf>,
    pub pins: PathBuf,
}

/// Who keeps store paths from being collected.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Holder {
    /// The generations of one profile.
    Profile(PathBuf),
    /// The project folder of a direnv shell.
    DevShell(PathBuf),
    /// A `result` link of `nix build`.
    Result(PathBuf),
    Pin(PathBuf),
    Tried,
    Other(PathBuf),
    /// Programs and what `/run` points at.
    Running,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub path: PathBuf,
    pub target: String,
    /// Seconds since the epoch.
    pub modified: Option<u64>,
}

impl Link {
    pub(crate) fn new(path: PathBuf, target: String) -> Self {
        let modified = path
            .symlink_metadata()
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|age| age.as_secs());

        Self {
            path,
            target,
            modified,
        }
    }
}

impl Holder {
    pub(crate) fn of(link: &str, places: &Places) -> Self {
        let path = Path::new(link);

        // Nix names what a process uses `{nix-process:12}`, or `{censored}` for other users.
        if link.starts_with('{') || path.starts_with("/proc") || path.starts_with("/run") {
            return Self::Running;
        }

        if places
            .tried
            .as_ref()
            .is_some_and(|tried| path.starts_with(tried))
        {
            return Self::Tried;
        }

        if path.starts_with(&places.pins) {
            return Self::Pin(path.to_owned());
        }

        if let Some(project) = dev_shell(link) {
            return Self::DevShell(project);
        }

        if let Some((name, _)) = generation_number(path)
            && in_profiles(path)
        {
            return Self::Profile(path.with_file_name(name));
        }

        if is_result(path) {
            Self::Result(path.to_owned())
        } else {
            Self::Other(path.to_owned())
        }
    }
}

fn dev_shell(link: &str) -> Option<PathBuf> {
    let [project, layouts] = DIRENV;

    if let Some((folder, _)) = link.split_once(project) {
        return Some(PathBuf::from(folder));
    }

    let (cache, inside) = link.split_once(layouts)?;
    let layout = Path::new(inside).components().next()?;

    matches!(layout, Component::Normal(_))
        .then(|| Path::new(&format!("{cache}{layouts}")).join(layout))
}

/// The names that nh takes for the output of a build.
fn is_result(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("result"))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
}

/// One line of `nix-store --gc --print-roots`. Newer versions of Nix quote the link.
pub fn parse(root: &str) -> Option<(String, &str)> {
    let (link, target) = root.rsplit_once(" -> ")?;

    if !target.starts_with("/nix/store/") {
        return None;
    }

    let plain = link
        .strip_prefix('"')
        .and_then(|quoted| quoted.strip_suffix('"'))
        .map_or_else(|| link.to_owned(), unquote);

    Some((plain, target))
}

fn unquote(quoted: &str) -> String {
    let mut chars = quoted.chars();
    let mut plain = String::with_capacity(quoted.len());

    while let Some(next) = chars.next() {
        plain.push(if next == '\\' {
            chars.next().unwrap_or(next)
        } else {
            next
        });
    }

    plain
}

#[cfg(test)]
mod tests;
