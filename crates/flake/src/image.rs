use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::render_string;
use serde::Deserialize;

use crate::command::Query;
use crate::error::FlakeError;
use crate::expr::IMAGE;
use crate::flake_target::Target;
use crate::nix::Nix;

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct ImageBuild {
    pub derivation: String,
    /// Relative to the output. Older image builders do not name it.
    pub file: Option<String>,
}

/// The image of `target` in one of the formats of `system.build.images`.
pub fn image_build(nix: &Nix, target: &Target, format: &str) -> Result<ImageBuild, FlakeError> {
    let apply = format!("({IMAGE}) {}", render_string(format));

    target.eval_json(nix, &Query::new("image", LONG_TIMEOUT).apply(&apply))
}
