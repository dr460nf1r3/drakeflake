//! Root writes walk from `/` with `O_NOFOLLOW` so a directory swapped for a symlink cannot redirect them.

mod folders;
pub mod owner;
mod remove;

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, Read as _, Write as _};
use std::os::fd::{AsFd as _, OwnedFd};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

pub use drakeflake_plan::resolve_parent as canonical;
use drakeflake_plan::{Refusal, ValidatedPlan, split_file_path};
use rustix::fs::{AtFlags, Mode, OFlags, Uid};
use rustix::io::Errno;

pub use self::folders::Folders;
use self::owner::Owner;
pub use self::owner::Trusted;

const DIR_FLAGS: OFlags = OFlags::DIRECTORY
    .union(OFlags::RDONLY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// 0644 for a new file, readable by unprivileged `nix` evaluation, from flags because the raw mode type is narrower on macOS.
const FILE_MODE: Mode = Mode::RUSR
    .union(Mode::WUSR)
    .union(Mode::RGRP)
    .union(Mode::ROTH);
const DIR_MODE: Mode = Mode::RWXU
    .union(Mode::RGRP)
    .union(Mode::XGRP)
    .union(Mode::ROTH)
    .union(Mode::XOTH);

pub struct Staged {
    pub dir: Rc<OwnedFd>,
    pub name: OsString,
    pub temp: String,
}

#[derive(Clone)]
pub struct Folder {
    fd: Rc<OwnedFd>,
    owner: Owner,
}

/// What to do with a folder on the way that does not exist yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    Create,
    Refuse,
}

fn failure(kind: io::ErrorKind, path: &Path, what: &str) -> io::Error {
    io::Error::new(kind, format!("{}: {what}", path.display()))
}

fn invalid(path: &Path, what: &str) -> io::Error {
    failure(io::ErrorKind::InvalidInput, path, what)
}

/// Carries the refusal, so the helper still exits with the refusal's code.
pub fn refused(refusal: Refusal) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, refusal)
}

fn open_dir(dir: &Path, missing: Missing, trusted: Trusted) -> io::Result<Folder> {
    let mut walked = PathBuf::from("/");
    let mut fd = rustix::fs::open("/", DIR_FLAGS, Mode::empty())?;
    let mut owner = checked_folder(&fd, &walked, trusted)?;

    for part in dir.components() {
        let name = match part {
            Component::RootDir => continue,
            Component::Normal(name) => name,
            Component::Prefix(_) | Component::CurDir | Component::ParentDir => {
                return Err(invalid(dir, "unexpected path component"));
            }
        };

        walked.push(name);
        fd = match rustix::fs::openat(&fd, name, DIR_FLAGS, Mode::empty()) {
            Err(Errno::NOENT) if missing == Missing::Create => {
                rustix::fs::mkdirat(&fd, name, DIR_MODE)?;
                let made = rustix::fs::openat(&fd, name, DIR_FLAGS, Mode::empty())?;
                owner::hand_over_new_folder(&made, &walked, owner, trusted)?;
                made
            }
            other => other?,
        };
        owner = checked_folder(&fd, &walked, trusted)?;
    }

    Ok(Folder {
        fd: Rc::new(fd),
        owner,
    })
}

fn checked_folder(fd: &OwnedFd, path: &Path, trusted: Trusted) -> io::Result<Owner> {
    let stat = rustix::fs::fstat(fd)?;
    let owner = Owner::from(&stat);
    owner::check_folder(path, owner, Mode::from_raw_mode(stat.st_mode), trusted)?;
    Ok(owner)
}

pub fn temp_name(name: &OsStr) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |age| age.as_nanos());

    temp_name_at(name, nanos)
}

/// The serial keeps two writes that read the same clock value apart.
pub fn temp_name_at(name: &OsStr, nanos: u128) -> String {
    format!(
        ".{}.tmp-{}-{nanos}-{}",
        name.to_string_lossy(),
        std::process::id(),
        drakeflake_plan::next_serial()
    )
}

pub fn write_file(path: &Path, content: &[u8], trusted: Trusted) -> io::Result<()> {
    let (dir_path, name) = split_file_path(path)?;
    let folder = open_dir(dir_path, Missing::Create, trusted)?;
    let temp = stage(&folder, name, content, trusted)?;
    let dir = folder.fd;

    rustix::fs::renameat(&dir, temp.as_str(), &dir, name)
        .map_err(io::Error::from)
        .inspect_err(|_| {
            // Best effort: the error being reported is the write's.
            rustix::fs::unlinkat(&dir, temp.as_str(), AtFlags::empty()).ok();
        })
}

fn stage(folder: &Folder, name: &OsStr, content: &[u8], trusted: Trusted) -> io::Result<String> {
    let dir = &folder.fd;
    let temp = temp_name(name);
    let mode = kept_mode(dir, name).unwrap_or(FILE_MODE);

    let fd = rustix::fs::openat(
        dir,
        temp.as_str(),
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        FILE_MODE,
    )?;

    let written = rustix::fs::fchmod(&fd, mode)
        .map_err(io::Error::from)
        .and_then(|()| owner::hand_over(&fd, folder.owner, trusted))
        .and_then(|()| {
            let mut file = File::from(fd);
            file.write_all(content)?;
            file.sync_all()
        });

    match written {
        Ok(()) => Ok(temp),
        Err(err) => {
            rustix::fs::unlinkat(dir, temp.as_str(), AtFlags::empty()).ok();
            Err(err)
        }
    }
}

/// An existing file keeps its permission bits, as the app's own writer keeps them, but never a set-id or sticky bit.
fn kept_mode(dir: &OwnedFd, name: &OsStr) -> Option<Mode> {
    let stat = rustix::fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW).ok()?;

    (rustix::fs::FileType::from_raw_mode(stat.st_mode) == rustix::fs::FileType::RegularFile)
        .then(|| Mode::from_raw_mode(stat.st_mode) & (Mode::RWXU | Mode::RWXG | Mode::RWXO))
}

/// Every file is staged and flushed before the first swap, so a failure up to then leaves the files as they were.
pub fn apply_plan(plan: &ValidatedPlan, trusted: Trusted) -> io::Result<()> {
    let mut staged = Vec::with_capacity(plan.plan().write.len());
    let mut folders = Folders::default();

    for (path, content) in plan.ordered_writes() {
        match stage_path(&mut folders, path, content.as_bytes(), trusted) {
            Ok(file) => staged.push(file),
            Err(err) => {
                discard(&staged);
                return Err(err);
            }
        }
    }

    commit(&mut folders, &staged, plan.removals(), trusted)
}

/// Removals are only renamed until every write landed, so a failure on either side undoes both.
pub fn commit(
    folders: &mut Folders,
    staged: &[Staged],
    removals: &[PathBuf],
    trusted: Trusted,
) -> io::Result<()> {
    let removed = match remove::set_aside(folders, removals, trusted) {
        Ok(removed) => removed,
        Err(err) => {
            discard(staged);
            return Err(err);
        }
    };

    if let Err(err) = swap_all(staged) {
        remove::put_back(&removed);
        return Err(err);
    }

    remove::finish(folders, &removed, trusted);
    Ok(())
}

/// Checked again on the folder descriptor the write goes through, so a file swapped after validation is refused.
pub fn stage_path(
    folders: &mut Folders,
    path: &Path,
    content: &[u8],
    trusted: Trusted,
) -> io::Result<Staged> {
    let (dir_path, name) = split_file_path(path)?;
    let folder = folders.open(dir_path, Missing::Create, trusted)?;
    drakeflake_plan::check_overwritable_at(folder.fd.as_fd(), name, path).map_err(refused)?;
    let temp = stage(&folder, name, content, trusted)?;

    Ok(Staged {
        dir: folder.fd,
        name: name.to_owned(),
        temp,
    })
}

pub fn swap_all(staged: &[Staged]) -> io::Result<()> {
    let mut done: Vec<Option<String>> = Vec::with_capacity(staged.len());

    for file in staged {
        match swap(file) {
            Ok(backup) => done.push(backup),
            Err(err) => {
                restore(staged, &done);
                discard(staged);
                return Err(err);
            }
        }
    }

    for (file, backup) in staged.iter().zip(&done) {
        if let Some(kept) = backup
            && let Err(err) = rustix::fs::unlinkat(&file.dir, kept.as_str(), AtFlags::empty())
        {
            crate::note(&format!(
                "{} was written, but its old copy {kept} stays next to it: {err}",
                file.name.to_string_lossy()
            ));
        }
    }

    Ok(())
}

fn swap(file: &Staged) -> io::Result<Option<String>> {
    let backup = temp_name(&file.name);

    // A hard link keeps the target in place until the rename replaces it.
    let kept = match rustix::fs::linkat(
        &file.dir,
        file.name.as_os_str(),
        &file.dir,
        backup.as_str(),
        AtFlags::empty(),
    ) {
        Ok(()) => true,
        Err(Errno::NOENT) => false,
        Err(_) => {
            match rustix::fs::renameat(&file.dir, file.name.as_os_str(), &file.dir, backup.as_str())
            {
                Ok(()) => true,
                Err(Errno::NOENT) => false,
                Err(err) => return Err(err.into()),
            }
        }
    };

    match rustix::fs::renameat(
        &file.dir,
        file.temp.as_str(),
        &file.dir,
        file.name.as_os_str(),
    ) {
        Ok(()) => Ok(kept.then_some(backup)),
        Err(err) => {
            if kept {
                rename_back(&file.dir, &backup, &file.name);

                // Renaming one hard link onto the other leaves both in place.
                rustix::fs::unlinkat(&file.dir, backup.as_str(), AtFlags::empty()).ok();
            }

            Err(err.into())
        }
    }
}

/// Best effort: the error being reported is the swap's.
fn restore(staged: &[Staged], done: &[Option<String>]) {
    for (file, backup) in staged.iter().zip(done).rev() {
        match backup {
            Some(kept) => rename_back(&file.dir, kept, &file.name),
            None => {
                rustix::fs::unlinkat(&file.dir, file.name.as_os_str(), AtFlags::empty()).ok();
            }
        }
    }
}

/// Best effort, but a file left under its temporary name has to be reported.
fn rename_back(dir: &OwnedFd, temp: &str, name: &OsStr) {
    if let Err(err) = rustix::fs::renameat(dir, temp, dir, name) {
        crate::note(&format!(
            "cannot restore {} from {temp}: {err}",
            name.to_string_lossy()
        ));
    }
}

fn discard(staged: &[Staged]) {
    for file in staged {
        rustix::fs::unlinkat(&file.dir, file.temp.as_str(), AtFlags::empty()).ok();
    }
}

pub fn read_user_file(path: &Path, limit: u64, owner: Option<Uid>) -> io::Result<Vec<u8>> {
    let (dir_path, name) = split_file_path(path)?;

    // Only read, and the file itself must belong to the user, whoever owns its folder.
    let dir = open_dir(dir_path, Missing::Refuse, Trusted::Anyone)?.fd;
    let fd = rustix::fs::openat(
        &dir,
        name,
        // Neither a FIFO nor a device may block the open or become the
        // controlling terminal. The `fstat` below refuses them.
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOCTTY,
        Mode::empty(),
    )?;

    let stat = rustix::fs::fstat(&fd)?;

    // The helper must not copy out a secret that only root or another user can read.
    if rustix::fs::FileType::from_raw_mode(stat.st_mode) != rustix::fs::FileType::RegularFile
        || Uid::from_raw(stat.st_uid).is_root()
        || owner.is_some_and(|uid| uid != Uid::from_raw(stat.st_uid))
        || u64::try_from(stat.st_size).map_or(true, |size| size > limit)
    {
        return Err(invalid(
            path,
            "not a regular file of the user within the size limit",
        ));
    }

    let mut content = Vec::new();
    File::from(fd).take(limit).read_to_end(&mut content)?;
    Ok(content)
}
