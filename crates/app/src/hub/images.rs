mod boot;
mod build;
mod save;

use core::fmt;
use std::sync::Arc;

pub use boot::start_image;
pub(super) use build::build_args;
pub use build::build_image;
use drakeflake_flake::{FlakeError, Nix, Query, SystemKind, Target};
pub use save::save_image;

use super::session::Session;
use super::{Capabilities, Hub, HubError, ImagesMsg};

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

pub fn load_image_formats(owner: &Arc<Hub>, host: Option<String>) {
    let epoch = owner.session().target_epoch();

    owner.spawn_background("image-formats", move |hub, nix| {
        let result = image_target(hub.session(), host.as_deref())
            .map_err(ImageError::Target)
            .and_then(|target| image_formats(nix, &target));

        match &result {
            Ok(formats) => log::debug!("image formats of {host:?}: {}", formats.len()),
            Err(error) => log::warn!("image formats of {host:?}: {error}"),
        }

        hub.post_about_target(epoch, |mail| {
            mail.images.post(ImagesMsg::Formats { host, result });
        });
    });
}

fn image_formats(nix: &Nix, target: &Target) -> Result<Vec<String>, ImageError> {
    let query = Query::new("image list", drakeflake_exec::SHORT_TIMEOUT)
        .attr(".config.system.build.images")
        .apply("builtins.attrNames");

    target.eval_json(nix, &query).map_err(image_list_error)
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
