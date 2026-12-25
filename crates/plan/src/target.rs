//! The helper runs as root on a plan from the unprivileged app, so these checks are the security boundary and never follow symlinks or `..` out of a flake.

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{ErrorKind, Read as _};
use std::os::fd::{BorrowedFd, OwnedFd};
use std::path::{Component, Path};

use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use rustix::io::Errno;
use serde_json::{Map, Value};

use crate::header::{has_generated_header, state_line};
use crate::refusal::Refusal;
use crate::root::find_flake_root;
use crate::syntax::{Parser, check_syntax};

/// Enough for the header, and for an empty file padded with blank lines.
const READ_LIMIT: u64 = 64 * 1024;
const OPEN_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::NONBLOCK)
    .union(OFlags::NOCTTY)
    .union(OFlags::CLOEXEC);

pub fn check_write_target(target: &Path) -> Result<(), Refusal> {
    check_path_shape(target)?;
    check_in_flake(target)?;
    check_overwritable(target)
}

/// Without the flake rule, because the app's output file may be configured anywhere.
pub fn check_local_write_target(target: &Path) -> Result<(), Refusal> {
    check_path_shape(target)?;
    check_overwritable(target)
}

pub fn check_path_shape(target: &Path) -> Result<(), Refusal> {
    if !target.is_absolute() {
        return Err(Refusal::NotAbsolute);
    }

    if target
        .components()
        .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(Refusal::ParentDir);
    }

    if target.extension().is_none_or(|ext| ext != "nix") {
        return Err(Refusal::NotNixFile);
    }

    Ok(())
}

/// The nearest existing folder is resolved, so a symlinked folder cannot lead out of the flake.
fn check_in_flake(target: &Path) -> Result<(), Refusal> {
    let existing = target
        .ancestors()
        .skip(1)
        .find(|dir| dir.is_dir())
        .ok_or(Refusal::NoExistingParent)?;

    let existing = existing
        .canonicalize()
        .map_err(|err| Refusal::io("resolve", existing, err))?;

    if existing.starts_with("/nix/store") {
        return Err(Refusal::InNixStore(existing));
    }

    if find_flake_root(&existing).is_none() {
        return Err(Refusal::NotInFlake(existing));
    }

    Ok(())
}

/// Read through one descriptor, so the file checked is the file read, and a FIFO or device cannot block or flood the check.
fn check_overwritable(target: &Path) -> Result<(), Refusal> {
    inspect_overwritable(rustix::fs::open(target, OPEN_FLAGS, Mode::empty()), target)
}

/// The same check on the folder descriptor a write or removal will use, so the two cannot diverge.
pub fn check_overwritable_at(
    dir: BorrowedFd<'_>,
    name: &OsStr,
    target: &Path,
) -> Result<(), Refusal> {
    inspect_overwritable(
        rustix::fs::openat(dir, name, OPEN_FLAGS, Mode::empty()),
        target,
    )
}

fn inspect_overwritable(opened: rustix::io::Result<OwnedFd>, target: &Path) -> Result<(), Refusal> {
    let fd = match opened {
        Ok(fd) => fd,
        Err(Errno::NOENT) => return Ok(()),
        // `O_NOFOLLOW` fails with `ELOOP` on a symlink, which is refused, not followed.
        Err(Errno::LOOP) => return Err(Refusal::NotRegularFile),
        Err(err) => return Err(Refusal::inspect(target, err.into())),
    };

    let stat = rustix::fs::fstat(&fd).map_err(|err| Refusal::inspect(target, err.into()))?;

    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err(Refusal::NotRegularFile);
    }

    let mut bytes = Vec::new();
    File::from(fd)
        .take(READ_LIMIT)
        .read_to_end(&mut bytes)
        .map_err(|err| Refusal::io("read", target, err))?;

    let current = String::from_utf8_lossy(&bytes);
    let whole = u64::try_from(stat.st_size).is_ok_and(|size| size <= READ_LIMIT);

    if has_generated_header(&current) || (whole && current.trim().is_empty()) {
        Ok(())
    } else {
        Err(Refusal::NotGenerated(target.to_path_buf()))
    }
}

pub fn check_write_content(text: &str, parser: &Parser) -> Result<(), Refusal> {
    check_generated_content(text)?;
    check_syntax(parser, text)?;

    Ok(())
}

pub fn check_generated_content(text: &str) -> Result<(), Refusal> {
    if !has_generated_header(text) {
        return Err(Refusal::NotModule);
    }

    check_state_line(text)
}

/// Whether the settings in it are readable is checked by the app, so root never parses them.
fn check_state_line(text: &str) -> Result<(), Refusal> {
    state_line(text).map_or(Ok(()), |line| {
        serde_json::from_str::<Map<String, Value>>(line)
            .map(drop)
            .map_err(Refusal::StateLine)
    })
}

pub fn check_remove_target(target: &Path) -> Result<(), Refusal> {
    check_write_target(target)?;
    check_removable(target)
}

pub fn check_local_remove_target(target: &Path) -> Result<(), Refusal> {
    check_local_write_target(target)?;
    check_removable(target)
}

fn check_removable(target: &Path) -> Result<(), Refusal> {
    match fs::symlink_metadata(target) {
        #[expect(
            clippy::filetype_is_file,
            reason = "only regular files are removed, never a symlink or special file"
        )]
        Ok(meta) if meta.file_type().is_file() => Ok(()),
        Ok(_) => Err(Refusal::NotRemovable),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
        Err(err) => Err(Refusal::inspect(target, err)),
    }
}

/// The removal's own descriptor, for the same reason as `check_overwritable_at`.
pub fn check_removable_at(dir: BorrowedFd<'_>, name: &OsStr, target: &Path) -> Result<(), Refusal> {
    match rustix::fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) if FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile => Ok(()),
        Ok(_) => Err(Refusal::NotRemovable),
        Err(Errno::NOENT) => Ok(()),
        Err(err) => Err(Refusal::inspect(target, err.into())),
    }
}

#[cfg(test)]
mod tests;
