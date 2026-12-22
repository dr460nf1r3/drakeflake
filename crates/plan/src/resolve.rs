use std::io;
use std::path::{Path, PathBuf};

fn invalid(path: &Path, what: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("{}: {what}", path.display()),
    )
}

/// Resolved once so a flake behind a symlink works while the writes themselves never resolve again.
pub fn resolve_parent(path: &Path) -> io::Result<PathBuf> {
    // A symlink as the file itself must stay visible to the checks and to `O_NOFOLLOW`.
    let (dir, name) = match (path.parent(), path.file_name()) {
        (Some(dir), Some(name)) if path.is_absolute() => (dir, name),
        _ => return Err(invalid(path, "not an absolute file path")),
    };

    let existing = dir
        .ancestors()
        .find(|ancestor| ancestor.exists())
        .ok_or_else(|| invalid(path, "no existing ancestor"))?;

    let missing = dir
        .strip_prefix(existing)
        .map_err(|err| invalid(path, &format!("cannot split the path ({err})")))?;

    Ok(existing.canonicalize()?.join(missing).join(name))
}
