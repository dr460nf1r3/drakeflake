//! Root writes only into folders of root or the caller.

use std::io::{self, ErrorKind};
use std::os::fd::AsFd;
use std::path::Path;

use rustix::fs::{Dir, Gid, Mode, Stat, Uid};

use super::failure;

/// Whose folders a write may enter or create files in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trusted {
    /// An unprivileged run, which the kernel already keeps to the user's own rights.
    Anyone,
    RootAnd(Uid),
}

impl Trusted {
    /// Without `PKEXEC_UID` or `SUDO_UID` a root run trusts only root's folders.
    pub fn current() -> Self {
        Self::of_caller(crate::lock::caller_uid().unwrap_or(Uid::ROOT))
    }

    pub fn of_caller(caller: Uid) -> Self {
        if rustix::process::geteuid().is_root() {
            Self::RootAnd(caller)
        } else {
            Self::Anyone
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner {
    pub uid: Uid,
    pub gid: Gid,
}

impl From<&Stat> for Owner {
    fn from(stat: &Stat) -> Self {
        Self {
            uid: Uid::from_raw(stat.st_uid),
            gid: Gid::from_raw(stat.st_gid),
        }
    }
}

/// Whoever may write to a folder can swap its entries unless the sticky bit keeps them to their own.
/// A group on the caller's own folder is the caller's choice, on root's folder it would steer a root write.
pub fn check_folder(path: &Path, owner: Owner, mode: Mode, trusted: Trusted) -> io::Result<()> {
    let Trusted::RootAnd(caller) = trusted else {
        return Ok(());
    };

    if !owner.uid.is_root() && owner.uid != caller {
        let why = format!(
            "owned by uid {}, neither root nor the caller",
            owner.uid.as_raw()
        );

        return Err(failure(ErrorKind::PermissionDenied, path, &why));
    }

    if mode.contains(Mode::SVTX) {
        return Ok(());
    }

    if mode.contains(Mode::WOTH) {
        return Err(failure(
            ErrorKind::PermissionDenied,
            path,
            "writable by everyone without the sticky bit",
        ));
    }

    if owner.uid.is_root() && mode.contains(Mode::WGRP) {
        return Err(failure(
            ErrorKind::PermissionDenied,
            path,
            "owned by root but writable by its group, remove that right with chmod g-w",
        ));
    }

    Ok(())
}

/// A caller can swap the new folder for one of root's before it is opened, so only an empty one changes hands.
pub fn hand_over_new_folder(
    fd: impl AsFd,
    path: &Path,
    owner: Owner,
    trusted: Trusted,
) -> io::Result<()> {
    if trusted == Trusted::Anyone {
        return Ok(());
    }

    for entry in Dir::read_from(&fd)? {
        if !matches!(entry?.file_name().to_bytes(), b"." | b"..") {
            return Err(failure(
                ErrorKind::PermissionDenied,
                path,
                "replaced while it was created",
            ));
        }
    }

    hand_over(fd, owner, trusted)
}

/// Files root creates belong to the folder's owner, so the user can later write them without root.
pub fn hand_over(fd: impl AsFd, owner: Owner, trusted: Trusted) -> io::Result<()> {
    match trusted {
        Trusted::Anyone => Ok(()),
        Trusted::RootAnd(_) => {
            rustix::fs::fchown(fd, Some(owner.uid), Some(owner.gid)).map_err(io::Error::from)
        }
    }
}
