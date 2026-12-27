use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::{Target, image_build};

use super::super::argv::{arg, echo};
use super::super::listing::readable;
use super::super::operations::{Exclusive, Operation, Outcome};
use super::super::{Hub, HubError, ImagesMsg};
use super::{image_target, is_format_name};

impl Exclusive {
    fn build_image(&self, target: &Target, format: String) -> Outcome {
        let outcome = self.build_format(target, &format);

        if matches!(outcome, Outcome::Failed) {
            self.mail().images.post(ImagesMsg::Failed {
                format,
                host: target.host.to_string(),
            });
        }

        outcome
    }

    fn build_format(&self, target: &Target, format: &str) -> Outcome {
        let root = match drakeflake_fs::cache_dir() {
            Ok(root) => root,
            Err(error) => {
                self.console().error(error.to_string());
                return Outcome::Failed;
            }
        };

        let dir = root.join("images");
        if let Err(err) = std::fs::create_dir_all(&dir) {
            log::warn!("cannot create {}: {err}", dir.display());
        }

        let link = dir.join(format);
        let Some(cwd) = target.local_dir().or_else(|| self.work_dir()) else {
            return Outcome::Failed;
        };

        self.console()
            .log(format!("Building the {format} image of {}…", target.host));

        let evaluated = {
            let _activity = self
                .console()
                .activity("image", format!("Evaluating the {format} image…"));

            image_build(self.nix(), target, format)
        };

        let image = match evaluated {
            Ok(image) => image,
            Err(error) if error.is_cancelled() => return Outcome::Cancelled,
            Err(error) => {
                self.console().error(error.to_string());
                return Outcome::Failed;
            }
        };

        let args = build_args(&format!("{}^out", image.derivation), &link);

        self.console().log(echo(OsStr::new("nix"), &args));
        let built = self.stream_pty(OsStr::new("nix"), &args, &cwd);
        if !built.is_success() {
            return built;
        }

        let Some(file) = image_file(&link, image.file.as_deref()) else {
            self.console()
                .error("The build finished but produced no image file.");
            return Outcome::Failed;
        };

        self.console()
            .log(format!("Image ready: {}", file.display()));
        log::debug!(
            "image size: {} bytes",
            std::fs::metadata(&file).map_or(0, |meta| meta.len())
        );
        self.mail().images.post(ImagesMsg::Built {
            format: format.to_owned(),
            host: target.host.to_string(),
            file,
            efi: image.efi,
        });
        Outcome::Succeeded
    }
}

pub fn build_image(hub: &Arc<Hub>, host: Option<&str>, format: String) -> Result<(), HubError> {
    if !is_format_name(&format) {
        return Err(HubError::invalid(format!(
            "\"{format}\" is not an image format"
        )));
    }

    let target = image_target(hub.session(), host)?;

    hub.spawn_exclusive(Operation::Image, move |run| {
        run.build_image(&target, format)
    })
}

fn image_file(link: &Path, declared: Option<&str>) -> Option<PathBuf> {
    let declared = declared.and_then(|relative| inside_output(link, relative));

    declared.or_else(|| {
        log::debug!("using the largest file of {}", link.display());
        largest_file(&canonical_or_log(link)?)
    })
}

fn inside_output(link: &Path, relative: &str) -> Option<PathBuf> {
    let output = canonical_or_log(link)?;
    let file = canonical_or_log(&output.join(relative))?;

    if file.starts_with(&output) && file.is_file() {
        Some(file)
    } else {
        log::warn!("ignoring the image's filePath {relative}: not a file in the image");
        None
    }
}

fn canonical_or_log(path: &Path) -> Option<PathBuf> {
    path.canonicalize()
        .inspect_err(|err| log::warn!("cannot resolve {}: {err}", path.display()))
        .ok()
}

pub fn build_args(installable: &str, link: &Path) -> Vec<OsString> {
    drakeflake_flake::NIX_FEATURES
        .iter()
        .map(arg)
        .chain([
            arg("build"),
            arg(installable),
            arg("--out-link"),
            arg(link),
            arg("-L"),
        ])
        .collect()
}

fn largest_file(output: &Path) -> Option<PathBuf> {
    let root = canonical_or_log(output)?;

    if root.is_file() {
        return Some(root);
    }

    largest_file_at(&root, &root, 0).map(|(_, path)| path)
}

fn largest_file_at(root: &Path, dir: &Path, depth: usize) -> Option<(u64, PathBuf)> {
    const MAX_DEPTH: usize = 32;

    if depth > MAX_DEPTH {
        return None;
    }

    let entries = std::fs::read_dir(dir)
        .inspect_err(|err| log::warn!("cannot list {}: {err}", dir.display()))
        .ok()?;

    readable(entries, dir)
        .filter_map(|entry| {
            let path = entry.path();

            if entry.file_type().ok()?.is_dir() {
                return largest_file_at(root, &path, depth + 1);
            }

            let real = path
                .canonicalize()
                .ok()
                .filter(|real| real.starts_with(root))?;

            let meta = std::fs::metadata(&real)
                .ok()
                .filter(std::fs::Metadata::is_file)?;

            Some((meta.len(), real))
        })
        .max_by_key(|(len, _)| *len)
}

#[cfg(test)]
mod tests;
