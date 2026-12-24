use std::ffi::OsString;
use std::io;
use std::os::fd::{AsFd as _, OwnedFd};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use drakeflake_plan::split_file_path;
use rustix::fs::AtFlags;
use rustix::io::Errno;

use super::{Folders, Missing, Trusted, refused, rename_back, temp_name};

/// A removed file under a temporary name, so a later failure can put it back.
pub struct SetAside {
    folder: PathBuf,
    dir: Rc<OwnedFd>,
    name: OsString,
    backup: String,
}

pub fn set_aside(
    folders: &mut Folders,
    paths: &[PathBuf],
    trusted: Trusted,
) -> io::Result<Vec<SetAside>> {
    let mut removed = Vec::with_capacity(paths.len());

    for path in paths {
        match set_aside_one(folders, path, trusted) {
            Ok(Some(item)) => removed.push(item),
            Ok(None) => {}
            Err(err) => {
                put_back(&removed);
                return Err(err);
            }
        }
    }

    Ok(removed)
}

fn set_aside_one(
    folders: &mut Folders,
    path: &Path,
    trusted: Trusted,
) -> io::Result<Option<SetAside>> {
    let (dir_path, name) = split_file_path(path)?;
    let dir = match folders.open(dir_path, Missing::Refuse, trusted) {
        Ok(folder) => folder.fd,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };

    drakeflake_plan::check_overwritable_at(dir.as_fd(), name, path)
        .and_then(|()| drakeflake_plan::check_removable_at(dir.as_fd(), name, path))
        .map_err(refused)?;

    let backup = temp_name(name);

    match rustix::fs::renameat(&dir, name, &dir, backup.as_str()) {
        Ok(()) => Ok(Some(SetAside {
            folder: dir_path.to_path_buf(),
            dir,
            name: name.to_owned(),
            backup,
        })),
        Err(Errno::NOENT) => Ok(None),
        Err(err) => Err(err.into()),
    }
}

/// Best effort: the error being reported is the one that stopped the plan.
pub fn put_back(removed: &[SetAside]) {
    for item in removed.iter().rev() {
        rename_back(&item.dir, &item.backup, &item.name);
    }
}

/// Every write landed, so the files are gone for good even if a backup stays behind.
/// A folder goes only when a file in it was removed, so an absent target never takes a folder with it.
pub fn finish(folders: &mut Folders, removed: &[SetAside], trusted: Trusted) {
    for item in removed {
        if let Err(err) = rustix::fs::unlinkat(&item.dir, item.backup.as_str(), AtFlags::empty()) {
            crate::note(&format!(
                "{} was removed, but its old copy {} stays in the folder: {err}",
                item.name.to_string_lossy(),
                item.backup
            ));
            continue;
        }

        if let Ok((parent, dir_name)) = split_file_path(&item.folder)
            && let Ok(parent) = folders.open(parent, Missing::Refuse, trusted)
        {
            rustix::fs::unlinkat(&parent.fd, dir_name, AtFlags::REMOVEDIR).ok();
        }
    }
}
