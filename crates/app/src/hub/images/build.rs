use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::{Nix, Target};

use super::super::argv::{arg, echo};
use super::super::listing::readable;
use super::super::operations::{Exclusive, Outcome, Reporting};
use super::super::{Hub, HubError, ImagesMsg};
use super::{image_target, is_format_name};

impl Exclusive {
    fn build_image(&self, target: &Target, format: String) -> Outcome {
        let installable = match target.installable(&format!(".config.system.build.images.{format}"))
        {
            Ok(installable) => installable,
            Err(error) => {
                self.console().error(error.to_string());
                return Outcome::Failed;
            }
        };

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

        let link = dir.join(&format);
        let Some(cwd) = target.local_dir().or_else(|| self.work_dir()) else {
            return Outcome::Failed;
        };

        let args = build_args(&installable, &link);

        self.console()
            .log(format!("Building the {format} image of {}…", target.host));
        self.console().log(echo(OsStr::new("nix"), &args));
        let built = self.stream_pty(OsStr::new("nix"), &args, &cwd);
        if !built.is_success() {
            return built;
        }

        let Some(file) = image_file(self.nix(), target, &installable, &link) else {
            self.console()
                .error("The build finished but produced no image file.".to_owned());
            return Outcome::Failed;
        };

        self.console()
            .log(format!("Image ready: {}", file.display()));
        log::debug!(
            "image size: {} bytes",
            std::fs::metadata(&file).map_or(0, |meta| meta.len())
        );
        self.mail().images.post(ImagesMsg::Built { format, file });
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

    hub.spawn_exclusive("image", Reporting::Shown, move |run| {
        run.build_image(&target, format)
    })
}

fn image_file(nix: &Nix, target: &Target, installable: &str, link: &Path) -> Option<PathBuf> {
    let declared = target
        .run_nix(
            nix,
            ["eval", "--raw", &format!("{installable}.passthru.filePath")],
            drakeflake_exec::SHORT_TIMEOUT,
        )
        .inspect_err(|error| log::debug!("image has no declared filePath: {error}"))
        .ok()
        .and_then(|relative| inside_output(link, relative.trim()));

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

fn build_args(installable: &str, link: &Path) -> Vec<OsString> {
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
