use std::path::{Path, PathBuf};

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::render_string;

use crate::command::run_nix;
use crate::error::FlakeError;
use crate::expr::{MANUAL, fill};
use crate::flake_target::{Target, flake_ref};
use crate::nix::Nix;
use crate::pool::with_eval_slot;

pub fn build_options_json(nix: &Nix, target: &Target) -> Result<PathBuf, FlakeError> {
    let own = format!(
        "{}.config.system.build.manual.optionsJSON",
        target.config_ref()?
    );

    let cwd = target.local_dir();
    let expr = manual_expr(target)?;

    let stdout = build(
        nix,
        cwd.as_deref(),
        &[
            "build",
            "--no-link",
            "--print-out-paths",
            "--impure",
            "--expr",
            &expr,
        ],
    )
    .or_else(|forced| {
        // A replaced load is not a failure: no fallback build.
        if forced.is_cancelled() || nix.is_cancelled() {
            return Err(forced);
        }

        log::warn!(
            "building the manual with all modules failed. Trying the configuration's own manual"
        );
        build(
            nix,
            cwd.as_deref(),
            &["build", "--no-link", "--print-out-paths", &own],
        )
        .map_err(|plain| match plain {
            stopped if stopped.is_cancelled() || stopped.is_timeout() => stopped,
            other => FlakeError::ManualBuilds {
                forced: Box::new(forced),
                plain: Box::new(other),
            },
        })
    })?;

    let file = options_json_in(&stdout)?;

    log::debug!("options.json: {}", file.display());
    Ok(file)
}

fn options_json_in(stdout: &str) -> Result<PathBuf, FlakeError> {
    let out = stdout
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with('/'))
        .ok_or(FlakeError::NoOutputPath)?;

    // NixOS installs the manual under `share/doc/nixos`, nix-darwin under `share/doc/darwin`.
    ["nixos", "darwin"]
        .iter()
        .map(|doc| {
            Path::new(out)
                .join("share/doc")
                .join(doc)
                .join("options.json")
        })
        .find(|file| file.is_file())
        .ok_or_else(|| FlakeError::NoOptionsJson(out.to_owned()))
}

fn manual_expr(target: &Target) -> Result<String, FlakeError> {
    let flake = render_string(&flake_ref(&target.flake));
    let host = render_string(target.host.as_str());

    fill(
        MANUAL,
        &[
            ("__FLAKE__", &flake),
            ("__ATTR__", target.kind.attr()),
            ("__HOST__", &host),
        ],
    )
}

fn build(nix: &Nix, cwd: Option<&Path>, args: &[&str]) -> Result<String, FlakeError> {
    with_eval_slot(nix, || run_nix(nix, cwd, args, LONG_TIMEOUT))?
}

#[cfg(test)]
mod tests;
