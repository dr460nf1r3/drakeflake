//! The files of a new project with a development shell. Nothing here runs or writes anything.

mod template;

use core::fmt::Write as _;

use drakeflake_edit::dotted;
use drakeflake_render::{PackageAttr, render_attr_name, split_option_name};
pub use template::Template;

/// Loads the shell `default` of the flake beside it.
pub const ENVRC_TEXT: &str = "use flake\n";

/// A shell to paste into the outputs of a flake that has `nixpkgs` as an argument.
#[must_use = "the text is only built, nothing is written"]
pub fn lines_to_paste(name: &str, platform: &str, packages: &[PackageAttr]) -> String {
    let name = render_attr_name(name);

    let mut listed = String::new();

    for package in packages {
        let path = split_option_name(package.as_str());
        _ = writeln!(listed, "      pkgs.{}", dotted(&path));
    }

    format!(
        "devShells.{platform}.{name} =
  let
    pkgs = nixpkgs.legacyPackages.{platform};
  in
  pkgs.mkShell {{
    packages = [
{listed}    ];
  }};"
    )
}

#[cfg(test)]
mod tests;
