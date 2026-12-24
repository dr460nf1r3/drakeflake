use core::fmt;
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::super::{Hub, ImagesMsg};

#[derive(Debug)]
struct CopyError {
    destination: PathBuf,
    source: std::io::Error,
}

impl fmt::Display for CopyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cannot copy to {}: {}",
            self.destination.display(),
            self.source
        )
    }
}

pub fn save_image(owner: &Arc<Hub>, file: PathBuf, destination: PathBuf) {
    owner.spawn_background("image-save", move |hub, _| {
        match copy_image(&file, &destination) {
            Ok(()) => hub.log(format!("Saved the image to {}", destination.display())),
            Err(error) => hub.log_error(error.to_string()),
        }

        hub.mail.images.post(ImagesMsg::Saved);
    });
}

fn copy_image(file: &Path, destination: &Path) -> Result<(), CopyError> {
    let bytes = replace_with_copy(file, destination).map_err(|source| {
        let error = CopyError {
            destination: destination.to_path_buf(),
            source,
        };

        log::error!("cannot save image {}: {error}", file.display());
        error
    })?;

    log::info!("image saved: {} ({bytes} bytes)", destination.display());
    Ok(())
}

/// Copied next to the target first, so a full disk or a quit leaves an older image as it was.
fn replace_with_copy(file: &Path, destination: &Path) -> std::io::Result<u64> {
    // A rename would replace a link instead of the image it names.
    let target = destination
        .canonicalize()
        .unwrap_or_else(|_| destination.to_path_buf());

    let mut name = OsString::from(".");
    name.push(target.file_name().unwrap_or_default());
    name.push(".drakeflake-part");
    let part = target.with_file_name(name);

    // A copy cut short by a quit is read-only, like the image it came from.
    std::fs::remove_file(&part).ok();

    let copied = std::fs::copy(file, &part).and_then(|bytes| {
        std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o644))?;
        std::fs::rename(&part, &target)?;
        Ok(bytes)
    });

    if copied.is_err() {
        std::fs::remove_file(&part).ok();
    }

    copied
}

#[cfg(test)]
mod tests;
