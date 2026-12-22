//! Relative to open folders and without following symlinks, so a swapped folder cannot redirect root.

use core::ffi::CStr;
use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::io::{self, ErrorKind};
use std::os::fd::{AsFd as _, BorrowedFd, OwnedFd};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, Dev, Dir, FileType, Mode, OFlags, Stat};

use super::{EntryKind, ScanLimits, ScanNode};

/// Kernel file systems and the store: never part of the root to wipe.
const SKIPPED: [&str; 5] = ["dev", "nix", "proc", "run", "sys"];

/// Hard stop for traversal: display depth only gates listing.
const MAX_DEPTH: usize = 64;

pub const DIR_FLAGS: OFlags = OFlags::DIRECTORY
    .union(OFlags::RDONLY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// Where a folder sits: its path below the root and its counterpart in the snapshot.
pub struct Level<'a> {
    pub rel: &'a Path,
    pub snapshot: Option<&'a OwnedFd>,
    pub depth: usize,
}

pub struct Walk<'a> {
    device: Dev,
    mounts: &'a HashSet<PathBuf>,
    limits: ScanLimits,
    visited: usize,
}

impl<'a> Walk<'a> {
    pub const fn new(device: Dev, mounts: &'a HashSet<PathBuf>, limits: ScanLimits) -> Self {
        Self {
            device,
            mounts,
            limits,
            visited: 0,
        }
    }

    pub fn dir(&mut self, fd: OwnedFd, level: &Level<'_>) -> ScanNode {
        let mut node = node(EntryKind::Dir, 0, 0);

        if level.depth > MAX_DEPTH {
            node.hidden += 1;
            return node;
        }

        let Ok(mut entries) = Dir::new(fd) else {
            node.denied = true;
            return node;
        };

        let listed = level.depth < self.limits.depth;
        let mut seen = 0_usize;

        while let Some(entry) = entries.next() {
            let entry = match entry {
                Ok(entry) if is_dot(entry.file_name()) => continue,
                other => other,
            };

            // The entry just read is the proof that something was left out.
            if seen >= self.limits.visit_per_dir || self.visited >= self.limits.visit_total {
                node.hidden += 1;
                break;
            }

            seen += 1;
            self.visited += 1;

            let found = entry.map_err(io::Error::from).and_then(|entry| {
                let name = OsStr::from_bytes(entry.file_name().to_bytes()).to_owned();
                let parent = entries_fd(&entries)?;
                self.entry(parent, name, level)
            });

            match found {
                Ok(Some((name, child))) => {
                    node.size += child.size;
                    node.files += child.files;

                    match name.into_string() {
                        Ok(name) if listed => node.children.push(ScanNode { name, ..child }),
                        Ok(_) | Err(_) => node.hidden += 1,
                    }
                }
                Ok(None) => {}
                Err(error) => node.hidden += u64::from(error.kind() != ErrorKind::NotFound),
            }
        }

        node
    }

    fn entry(
        &mut self,
        parent: BorrowedFd<'_>,
        name: OsString,
        level: &Level<'_>,
    ) -> io::Result<Option<(OsString, ScanNode)>> {
        if level.depth == 0 && SKIPPED.iter().any(|skip| name == *skip) {
            return Ok(None);
        }

        let child_rel = level.rel.join(&name);
        let stat = rustix::fs::statat(parent, &name, AtFlags::SYMLINK_NOFOLLOW)?;

        if stat.st_dev != self.device || self.mounts.contains(&child_rel) {
            return Ok(None);
        }

        // Only a missing entry means wiped. Any other error leaves it unknown, so it is hidden.
        let kept = match level.snapshot {
            None => None,
            Some(dir) => match rustix::fs::statat(dir, &name, AtFlags::SYMLINK_NOFOLLOW) {
                Ok(other) => Some((dir, other)),
                Err(rustix::io::Errno::NOENT) => None,
                Err(err) => return Err(err.into()),
            },
        };

        if file_type(&stat) != FileType::Directory {
            return Ok(kept.is_none().then(|| (name, leaf(&stat))));
        }

        let fd = open_same(parent, &name, &stat)?;
        let below = kept
            .filter(|(_, other)| file_type(other) == FileType::Directory)
            .and_then(|(dir, other)| open_same(dir.as_fd(), &name, &other).ok());

        let compared = below.is_some();
        let child = self.dir(
            fd,
            &Level {
                rel: &child_rel,
                snapshot: below.as_ref(),
                depth: level.depth + 1,
            },
        );

        let unchanged = compared
            && child.files == 0
            && child.children.is_empty()
            && child.hidden == 0
            && !child.denied;

        Ok((!unchanged).then_some((name, child)))
    }
}

/// The opened folder must be the one just inspected, not one swapped in since.
pub fn open_same(parent: BorrowedFd<'_>, name: &OsStr, seen: &Stat) -> io::Result<OwnedFd> {
    let fd = rustix::fs::openat(parent, name, DIR_FLAGS, Mode::empty())?;
    let opened = rustix::fs::fstat(&fd)?;

    if (opened.st_dev, opened.st_ino) == (seen.st_dev, seen.st_ino) {
        Ok(fd)
    } else {
        Err(io::Error::other("the folder changed while it was read"))
    }
}

fn entries_fd(entries: &Dir) -> io::Result<BorrowedFd<'_>> {
    entries.fd().map_err(io::Error::from)
}

const fn is_dot(name: &CStr) -> bool {
    matches!(name.to_bytes(), b"." | b"..")
}

const fn file_type(stat: &Stat) -> FileType {
    FileType::from_raw_mode(stat.st_mode)
}

const fn node(kind: EntryKind, size: u64, files: u64) -> ScanNode {
    ScanNode {
        name: String::new(),
        kind,
        size,
        files,
        children: Vec::new(),
        hidden: 0,
        denied: false,
    }
}

fn leaf(stat: &Stat) -> ScanNode {
    match file_type(stat) {
        FileType::RegularFile => node(EntryKind::File, u64::try_from(stat.st_size).unwrap_or(0), 1),
        FileType::Symlink => node(EntryKind::Link, 0, 1),
        FileType::Directory
        | FileType::Fifo
        | FileType::Socket
        | FileType::CharacterDevice
        | FileType::BlockDevice
        | FileType::Unknown => node(EntryKind::Other, 0, 1),
    }
}
