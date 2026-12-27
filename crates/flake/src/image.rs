use drakeflake_exec::{LONG_TIMEOUT, SHORT_TIMEOUT};
use drakeflake_render::render_string;
use serde::Deserialize;

use crate::command::Query;
use crate::error::FlakeError;
use crate::expr::{IMAGE, IMAGE_FORMATS};
use crate::flake_target::Target;
use crate::nix::Nix;

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct ImageBuild {
    pub derivation: String,
    /// Relative to the output. Older image builders do not name it.
    pub file: Option<String>,
    /// It has no boot code for a BIOS.
    pub efi: bool,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct ImageFormats {
    pub all: Vec<String>,
    /// Those the configuration of the host defines itself.
    pub own: Vec<String>,
}

pub fn image_formats(nix: &Nix, target: &Target) -> Result<ImageFormats, FlakeError> {
    target.eval_json(
        nix,
        &Query::new("image list", SHORT_TIMEOUT).apply(IMAGE_FORMATS),
    )
}

/// The image of `target` in one of the formats of `system.build.images`.
pub fn image_build(nix: &Nix, target: &Target, format: &str) -> Result<ImageBuild, FlakeError> {
    let apply = format!("({IMAGE}) {}", render_string(format));

    target.eval_json(nix, &Query::new("image", LONG_TIMEOUT).apply(&apply))
}
