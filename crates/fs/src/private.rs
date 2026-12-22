use std::fs::{self, DirBuilder};
use std::io::ErrorKind;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};

use rustix::process::Uid;

use crate::{DirsError, Unsafe};

const OWNER_ONLY: u32 = 0o700;
const GROUP_AND_OTHER: u32 = 0o077;

/// Reused only if it is a real folder of this user nobody else can enter, since the temp dir is shared.
pub fn private_dir(temp: &Path, uid: Uid) -> Result<PathBuf, DirsError> {
    let path = temp.join(format!("drakeflake-{uid}"));
    let refuse = |reason: Unsafe| DirsError {
        path: path.clone(),
        reason,
    };

    match DirBuilder::new().mode(OWNER_ONLY).create(&path) {
        Ok(()) => {}
        Err(err) if err.kind() == ErrorKind::AlreadyExists => {}
        Err(err) => return Err(refuse(Unsafe::Create(err))),
    }

    let meta = fs::symlink_metadata(&path).map_err(|err| refuse(Unsafe::Inspect(err)))?;

    if !meta.is_dir() {
        Err(refuse(Unsafe::NotAFolder))
    } else if meta.uid() != uid.as_raw() {
        Err(refuse(Unsafe::OtherOwner))
    } else if meta.mode() & GROUP_AND_OTHER != 0 {
        Err(refuse(Unsafe::OpenToOthers))
    } else {
        Ok(path)
    }
}

#[cfg(test)]
mod tests;
