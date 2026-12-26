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
    /// Shows a folder of a file system that is mounted elsewhere.
    pub is_bind: bool,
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
    let mut place = place.split(' ').skip(3);
    let mut origin = origin.split(' ');

    let folder = place.next()?;
    let point = unescape(place.next()?).into();
    let kind = unescape(origin.next()?);
    let device = unescape(origin.next()?);

    // Btrfs names the mounted subvolume in its options. Other file systems are mounted from `/`.
    let whole = origin
        .next()
        .unwrap_or_default()
        .split(',')
        .find_map(|option| option.strip_prefix("subvol="))
        .unwrap_or("/");

    Some(Mount {
        point,
        kind,
        device,
        is_bind: folder != whole,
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
