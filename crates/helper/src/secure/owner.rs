//! Root writes only into folders of root or the caller.

use std::io::{self, ErrorKind};
use std::os::fd::AsFd;
use std::path::Path;

use rustix::fs::{Gid, Mode, Stat, Uid};

use super::failure;

/// Whose folders a write may enter or create files in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trusted {
    /// An unprivileged run, which the kernel already keeps to the user's own rights.
    Anyone,
    RootAnd(u32),
}

impl Trusted {
    /// Without `PKEXEC_UID` or `SUDO_UID` a root run trusts only root's folders.
    pub fn current() -> Self {
        Self::of_caller(crate::lock::caller_uid().unwrap_or(0))
    }

    pub fn of_caller(caller: u32) -> Self {
        if rustix::process::geteuid().is_root() {
            Self::RootAnd(caller)
        } else {
            Self::Anyone
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner {
    pub uid: u32,
    pub gid: u32,
}

impl Owner {
    pub const fn of(stat: &Stat) -> Self {
        Self {
            uid: stat.st_uid,
            gid: stat.st_gid,
        }
    }
}

/// Anyone can swap entries in a world-writable folder unless the sticky bit keeps them to their own.
pub fn check_folder(path: &Path, owner: Owner, mode: Mode, trusted: Trusted) -> io::Result<()> {
    let Trusted::RootAnd(caller) = trusted else {
        return Ok(());
    };

    if owner.uid != 0 && owner.uid != caller {
        let why = format!("owned by uid {}, neither root nor the caller", owner.uid);
        return Err(failure(ErrorKind::PermissionDenied, path, &why));
    }

    if mode.contains(Mode::WOTH) && !mode.contains(Mode::SVTX) {
        return Err(failure(
            ErrorKind::PermissionDenied,
            path,
            "writable by everyone without the sticky bit",
        ));
    }

    Ok(())
}

/// Files root creates belong to the folder's owner, so the user can later write them without root.
pub fn hand_over(fd: impl AsFd, owner: Owner, trusted: Trusted) -> io::Result<()> {
    match trusted {
        Trusted::Anyone => Ok(()),
        Trusted::RootAnd(_) => rustix::fs::fchown(
            fd,
            Some(Uid::from_raw(owner.uid)),
            Some(Gid::from_raw(owner.gid)),
        )
        .map_err(io::Error::from),
    }
}
