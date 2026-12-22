use core::fmt;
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
    let bytes = std::fs::copy(file, destination).map_err(|source| {
        let error = CopyError {
            destination: destination.to_path_buf(),
            source,
        };

        log::error!("cannot save image {}: {error}", file.display());
        error
    })?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if let Err(err) =
            std::fs::set_permissions(destination, std::fs::Permissions::from_mode(0o644))
        {
            log::warn!("cannot make {} writable: {err}", destination.display());
        }
    }

    log::info!("image saved: {} ({bytes} bytes)", destination.display());
    Ok(())
}

#[cfg(test)]
mod tests;
