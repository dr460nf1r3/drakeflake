use core::mem::MaybeUninit;
use core::time::Duration;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::fd::{AsFd as _, BorrowedFd, OwnedFd};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use drakeflake_tray_core::watch::{Event, Source, WatchError, is_skipped};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::inotify::{self, CreateFlags, ReadFlags, Reader, WatchFlags};
use rustix::io::Errno;

/// A runaway tree must not exhaust the inotify limit.
const MAX_FOLDERS: usize = 4096;

const BUFFER_BYTES: usize = 8192;

const EVENTS: WatchFlags = WatchFlags::CREATE
    .union(WatchFlags::DELETE)
    .union(WatchFlags::MODIFY)
    .union(WatchFlags::CLOSE_WRITE)
    .union(WatchFlags::MOVED_FROM)
    .union(WatchFlags::MOVED_TO)
    .union(WatchFlags::ATTRIB)
    .union(WatchFlags::DELETE_SELF)
    .union(WatchFlags::MOVE_SELF);

#[derive(Default)]
struct Tree {
    folders: HashMap<i32, PathBuf>,
    full: bool,
}

impl Tree {
    fn add(&mut self, fd: BorrowedFd<'_>, dir: &Path) -> Result<(), WatchError> {
        if self.full {
            return Ok(());
        }

        if self.folders.len() >= MAX_FOLDERS {
            self.full = true;
            drakeflake_log::warn!("watching only the first {MAX_FOLDERS} folders of the flake");
            return Ok(());
        }

        let wd = match inotify::add_watch(fd, dir, EVENTS) {
            Ok(wd) => wd,
            // The folder vanished between its listing and the watch.
            Err(Errno::NOENT) => return Ok(()),
            // Such as a folder with keys of root. The rest of the flake is still watched.
            Err(Errno::ACCESS) => {
                drakeflake_log::warn!("{} is not watched: no permission", dir.display());
                return Ok(());
            }
            Err(error) => {
                return Err(WatchError::Folder {
                    path: dir.to_owned(),
                    reason: error.to_string(),
                });
            }
        };

        self.folders.insert(wd, dir.to_owned());

        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => {
                drakeflake_log::warn!("folders in {} are not watched: {error}", dir.display());
                return Ok(());
            }
        };

        for entry in entries.filter_map(|entry| {
            entry
                .inspect_err(|error| {
                    drakeflake_log::warn!("a folder in {} is not watched: {error}", dir.display());
                })
                .ok()
        }) {
            if self.full {
                break;
            }

            // A symlink can point outside the flake or form a loop, so only real folders count.
            let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());

            if is_folder && !is_skipped(&entry.file_name()) {
                self.add(fd, &entry.path())?;
            }
        }

        Ok(())
    }
}

pub struct Inotify {
    fd: OwnedFd,
    tree: Tree,
    buffer: [MaybeUninit<u8>; BUFFER_BYTES],
    root: PathBuf,
}

impl Source for Inotify {
    fn wait(&mut self, timeout: Duration) -> Result<Event, WatchError> {
        let timeout = Timespec::try_from(timeout)
            .map_err(|error| WatchError::Events(format!("bad timeout: {error}")))?;

        let mut fds = [PollFd::new(&self.fd, PollFlags::IN)];

        match poll(&mut fds, Some(&timeout)) {
            Ok(_) => {}
            Err(Errno::INTR) => return Ok(Event::Quiet),
            Err(error) => return Err(WatchError::Events(format!("poll failed: {error}"))),
        }

        let readable = fds
            .iter()
            .any(|polled| polled.revents().contains(PollFlags::IN));

        if !readable {
            return Ok(Event::Quiet);
        }

        self.drain()
    }
}

impl Inotify {
    fn drain(&mut self) -> Result<Event, WatchError> {
        let mut reader = Reader::new(&self.fd, &mut self.buffer);
        let mut drained = Event::Quiet;

        loop {
            let event = match reader.next() {
                Ok(event) => event,
                Err(Errno::AGAIN) => return Ok(drained),
                Err(Errno::INTR) => continue,
                Err(error) => return Err(WatchError::Events(error.to_string())),
            };

            let flags = event.events();
            let wd = event.wd();
            let name = event
                .file_name()
                .map(|name| OsStr::from_bytes(name.to_bytes()));

            // Swap files and `result` links do not change the configuration.
            if name.is_some_and(is_skipped) {
                continue;
            }

            drained = Event::Changed;

            if flags.contains(ReadFlags::IGNORED) {
                self.tree.folders.remove(&wd);
                continue;
            }

            let is_root = self
                .tree
                .folders
                .get(&wd)
                .is_some_and(|path| *path == self.root);

            if needs_new_tree(flags, is_root) {
                return Ok(Event::RootGone);
            }

            let created = flags.contains(ReadFlags::ISDIR)
                && flags.intersects(ReadFlags::CREATE | ReadFlags::MOVED_TO);

            let folder = name
                .filter(|_| created)
                .and_then(|name| self.tree.folders.get(&wd).map(|parent| parent.join(name)));

            if let Some(path) = folder {
                self.tree.add(self.fd.as_fd(), &path)?;
            }
        }
    }
}

pub fn open(folder: &Path) -> Result<Inotify, WatchError> {
    let fd = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)
        .map_err(|error| WatchError::Unavailable(format!("inotify: {error}")))?;

    let mut tree = Tree::default();
    tree.add(fd.as_fd(), folder)?;

    if tree.folders.is_empty() {
        return Err(WatchError::Missing(folder.to_owned()));
    }

    Ok(Inotify {
        fd,
        tree,
        buffer: [MaybeUninit::uninit(); BUFFER_BYTES],
        root: folder.to_owned(),
    })
}

/// After an overflow, folders created meanwhile have no watch, so the whole tree is built again.
fn needs_new_tree(flags: ReadFlags, is_root: bool) -> bool {
    if flags.contains(ReadFlags::QUEUE_OVERFLOW) {
        drakeflake_log::warn!("inotify dropped events, watching the flake anew");
        return true;
    }

    is_root && flags.intersects(ReadFlags::DELETE_SELF | ReadFlags::MOVE_SELF)
}

#[cfg(test)]
mod tests;
