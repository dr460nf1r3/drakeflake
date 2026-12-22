#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::fs::{self, File, Permissions};
use std::io::{self, ErrorKind, Write as _};
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Tells apart names made within the same nanosecond.
static SERIAL: AtomicU64 = AtomicU64::new(0);

const PRIVATE_MODE: u32 = 0o600;
/// What other users' tools such as the Nix daemon must be able to read.
const READABLE_MODE: u32 = 0o644;
const MODE_BITS: u32 = 0o7777;

/// The mode of a file that does not exist yet. An existing file keeps its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewFile {
    Private,
    Readable,
}

/// Follows a final symlink, so a link managed elsewhere (Home Manager) stays a link.
pub fn atomic_write(path: &Path, text: &str) -> io::Result<()> {
    let target = resolve_link(path)?;
    let temp = stage(&target, text, NewFile::Private)
        .map_err(|err| explain_read_only(path, &target, err))?;

    fs::rename(&temp, &target).inspect_err(|_| {
        fs::remove_file(&temp).ok();
    })?;

    sync_parent(&target)
}

/// A hidden sibling of `path`, so it is never taken for a module.
#[must_use = "only builds a name, nothing is created"]
pub fn sibling(path: &Path, tag: &str) -> PathBuf {
    let mut name = OsString::from(".");
    name.push(path.file_name().unwrap_or_default());
    name.push(format!(".{tag}-{}", unique_suffix()));

    path.with_file_name(name)
}

pub fn stage(path: &Path, text: &str, new_file: NewFile) -> io::Result<PathBuf> {
    let temp = sibling(path, "tmp");
    let kept_mode = fs::metadata(path)
        .ok()
        .map(|meta| meta.permissions().mode() & MODE_BITS);

    // Set again after the open, which the umask may narrow.
    let final_mode = match (kept_mode, new_file) {
        (Some(mode), _) => Some(mode),
        (None, NewFile::Readable) => Some(READABLE_MODE),
        (None, NewFile::Private) => None,
    };

    let written = File::options()
        .write(true)
        .create_new(true)
        .mode(PRIVATE_MODE)
        .open(&temp)
        .and_then(|mut file| {
            if let Some(mode) = final_mode {
                file.set_permissions(Permissions::from_mode(mode))?;
            }

            file.write_all(text.as_bytes())?;
            file.sync_all()
        });

    match written {
        Ok(()) => Ok(temp),
        Err(err) => {
            fs::remove_file(&temp).ok();
            Err(err)
        }
    }
}

fn resolve_link(path: &Path) -> io::Result<PathBuf> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => fs::canonicalize(path).map_err(|err| {
            io::Error::new(
                err.kind(),
                format!("{} is a link to a missing file: {err}", path.display()),
            )
        }),
        Ok(_) | Err(_) => Ok(path.to_path_buf()),
    }
}

fn explain_read_only(path: &Path, target: &Path, err: io::Error) -> io::Error {
    let read_only = matches!(
        err.kind(),
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem
    );

    if path == target || !read_only {
        return err;
    }

    io::Error::new(
        err.kind(),
        format!(
            "{} is a link to {}, which cannot be written: {err}",
            path.display(),
            target.display()
        ),
    )
}

/// Makes the rename itself survive a crash.
fn sync_parent(path: &Path) -> io::Result<()> {
    let parent = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        Some(_) | None => Path::new("."),
    };

    File::open(parent)?.sync_all()
}

fn unique_suffix() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |age| age.as_nanos());

    format!(
        "{}-{nanos}-{}",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    )
}
