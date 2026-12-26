use std::fs;
use std::path::{Path, PathBuf};

const MOUNTS: &str = "proc/self/mountinfo";
const SWAPS: &str = "proc/swaps";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    pub point: PathBuf,
    pub kind: String,
    /// A path such as `/dev/sda1`, or the name a virtual file system gives itself.
    pub device: String,
}

pub fn mounts(root: &Path) -> Option<Vec<Mount>> {
    Some(table(root, MOUNTS)?.lines().filter_map(mount).collect())
}

pub fn swaps(root: &Path) -> Option<Vec<PathBuf>> {
    Some(
        table(root, SWAPS)?
            .lines()
            .skip(1)
            .filter_map(|line| line.split_whitespace().next())
            .map(|path| unescape(path).into())
            .collect(),
    )
}

fn table(root: &Path, name: &str) -> Option<String> {
    let bytes = fs::read(root.join(name)).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn mount(line: &str) -> Option<Mount> {
    let (place, origin) = line.split_once(" - ")?;
    let mut origin = origin.split(' ');

    Some(Mount {
        point: unescape(place.split(' ').nth(4)?).into(),
        kind: unescape(origin.next()?),
        device: unescape(origin.next()?),
    })
}

/// The kernel escapes only these. The backslash comes last, or `\134040` would turn into a space.
fn unescape(field: &str) -> String {
    field
        .replace(r"\040", " ")
        .replace(r"\011", "\t")
        .replace(r"\012", "\n")
        .replace(r"\043", "#")
        .replace(r"\134", r"\")
}
