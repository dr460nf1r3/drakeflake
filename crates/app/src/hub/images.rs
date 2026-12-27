mod boot;
mod build;
mod save;

use core::fmt;
use std::sync::Arc;

pub use boot::start_image;
pub(super) use build::build_args;
pub use build::build_image;
use drakeflake_flake::{FlakeError, ImageFormats, SystemKind, Target};
pub use save::save_image;

use super::session::Session;
use super::{Capabilities, Hub, HubError, ImagesMsg, Ticket};

/// The formats of nixpkgs that were built and started in QEMU until the login, on hosts with
/// systemd-boot and with GRUB on a BIOS.
const PROVEN: [&str; 13] = [
    "amazon",
    "azure",
    "cloudstack",
    "hyperv",
    "iso",
    "iso-installer",
    "kubevirt",
    "oci",
    "qemu",
    "qemu-efi",
    "raw",
    "raw-efi",
    "vmware",
];

#[derive(Debug)]
pub enum ImageError {
    Target(HubError),
    NoImageBuilder,
    List(FlakeError),
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Target(error) => error.fmt(f),
            Self::NoImageBuilder => f.write_str(
                "This NixOS has no image builder (system.build.images needs NixOS 25.05 or newer).",
            ),
            Self::List(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for ImageError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Target(error) => Some(error),
            Self::List(error) => Some(error),
            Self::NoImageBuilder => None,
        }
    }
}

pub(super) fn image_target(session: &Session, host: Option<&str>) -> Result<Target, HubError> {
    if !Capabilities::selected(session).images {
        return Err(HubError::invalid(
            "Creating images needs a NixOS host on a NixOS machine.",
        ));
    }

    let target = session.target().ok_or(HubError::NoTarget)?;

    Ok(match host {
        None => target,
        Some(host) => Target {
            flake: target.flake,
            host: host.into(),
            kind: SystemKind::NixOs,
        },
    })
}

pub fn load_image_formats(owner: &Arc<Hub>, host: Option<String>) -> Ticket {
    owner.ask_about_target(
        "image-formats",
        move |job, _| {
            image_target(job.hub.session(), host.as_deref())
                .map_err(ImageError::Target)
                .and_then(|target| {
                    drakeflake_flake::image_formats(&job.nix, &target).map_err(image_list_error)
                })
                .map(offered)
                .inspect(|formats| log::debug!("image formats of {host:?}: {}", formats.len()))
        },
        |mail, reply| mail.images.post(ImagesMsg::Formats(reply)),
    )
}

fn offered(formats: ImageFormats) -> Vec<String> {
    let ImageFormats { all, own } = formats;

    all.into_iter()
        .filter(|format| own.contains(format) || PROVEN.contains(&format.as_str()))
        .collect()
}

fn image_list_error(error: FlakeError) -> ImageError {
    if error.missing_attribute() == Some("images") {
        ImageError::NoImageBuilder
    } else {
        ImageError::List(error)
    }
}

fn is_format_name(format: &str) -> bool {
    !format.is_empty()
        && format
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
}

#[cfg(test)]
mod tests;
