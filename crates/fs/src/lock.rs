use std::fs::File;
use std::io;
use std::path::Path;

/// Waits for a lock on a `.lock` file next to `path`, which an atomic write would replace.
/// It is held until the returned file is dropped.
pub fn lock_beside(path: &Path) -> io::Result<File> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let file = File::options()
        .create(true)
        .append(true)
        .open(path.with_extension("lock"))?;

    file.lock()?;
    Ok(file)
}
