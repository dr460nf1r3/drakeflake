use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::files::{entries, value};

const DISKS: &str = "sys/block";
/// `by-id` and `by-path` stay unread, since the first holds serial numbers.
const LINKS: [&str; 5] = [
    "disk/by-uuid",
    "disk/by-label",
    "disk/by-partuuid",
    "disk/by-partlabel",
    "mapper",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disk {
    /// Such as `nvme0n1`.
    pub name: String,
    pub medium: Option<Medium>,
    /// The disk can be told which blocks are free.
    pub trim: bool,
    pub removable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Medium {
    Rotating,
    Solid,
}

pub fn disks(root: &Path) -> Option<Vec<Disk>> {
    Some(
        entries(&root.join(DISKS))?
            .into_iter()
            // Loop devices, zram and the devices of LVM and LUKS have no hardware behind them.
            .filter(|(_, path)| path.join("device").exists())
            .map(|(name, path)| Disk {
                name,
                medium: match value(&path.join("queue/rotational")).as_deref() {
                    Some("0") => Some(Medium::Solid),
                    Some("1") => Some(Medium::Rotating),
                    Some(_) | None => None,
                },
                trim: value(&path.join("queue/discard_max_bytes"))
                    .and_then(|bytes| bytes.parse().ok())
                    .is_some_and(|bytes: u64| bytes > 0),
                removable: value(&path.join("removable")).as_deref() == Some("1"),
            })
            .collect(),
    )
}

/// Names such as `/dev/disk/by-uuid/1234-ABCD` with the device behind them, such as `/dev/sda1`.
pub fn disk_links(root: &Path) -> Option<BTreeMap<PathBuf, PathBuf>> {
    entries(&root.join("dev/disk"))?;

    Some(
        LINKS
            .iter()
            .flat_map(|folder| entries(&root.join("dev").join(folder)).unwrap_or_default())
            .filter_map(|(_, link)| {
                let device = fs::read_link(&link).ok()?;
                let name = link.strip_prefix(root).ok()?;

                Some((
                    Path::new("/").join(name),
                    Path::new("/dev").join(device.file_name()?),
                ))
            })
            .collect(),
    )
}
