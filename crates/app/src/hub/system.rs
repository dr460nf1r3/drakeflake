mod darwin;
mod home;
mod nixos;
#[cfg(test)]
mod tests;

use core::time::Duration;
use std::ffi::OsString;
use std::path::Path;

use drakeflake_exec::Context;
use drakeflake_file::ModuleKind;
use drakeflake_flake::{SystemKind, Target};
use home::Backups;
pub(super) use home::HomeAttempt;
pub use home::{HomeConflict, retry_with_backups};
pub(super) use nixos::activate_specialisation;

use super::Mode;
use super::argv::arg;
use super::generations::Generation;
use super::operations::{Exclusive, Outcome};
use super::rebuild::Rebuild;

const NH_HELP_TIMEOUT: Duration = Duration::from_secs(10);
const REVIEW_NEEDS_NH: &str = "Review needs nh (programs.nh.enable = true). Use Apply instead.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum System {
    NixOs,
    Darwin,
    Home,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct NhFeatures {
    pub elevation_strategy: bool,
    pub diff: bool,
    pub no_direnv: bool,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct NhElevation<'a> {
    pub program: Option<&'a Path>,
    pub features: NhFeatures,
}

impl NhElevation<'_> {
    pub fn args(self) -> Vec<OsString> {
        match self.program {
            Some(program) if self.features.elevation_strategy => {
                vec![arg("--elevation-strategy"), arg(program)]
            }
            Some(_) | None => Vec::new(),
        }
    }
}

impl NhFeatures {
    fn from_help(help: &str) -> Self {
        Self {
            elevation_strategy: help.contains("--elevation-strategy"),
            diff: help.contains("--diff"),
            no_direnv: help.contains("--no-direnv"),
        }
    }
}

impl From<SystemKind> for System {
    fn from(kind: SystemKind) -> Self {
        match kind {
            SystemKind::NixOs => Self::NixOs,
            SystemKind::Darwin => Self::Darwin,
            SystemKind::Home => Self::Home,
        }
    }
}

impl System {
    pub fn native() -> Self {
        SystemKind::native().into()
    }

    pub const fn nh_subcommand(self) -> &'static str {
        match self {
            Self::NixOs => "os",
            Self::Darwin => "darwin",
            Self::Home => "home",
        }
    }

    /// What to build. The rebuild tools find the output of a host on their own.
    pub fn installable(target: &Target) -> String {
        let (flake, name) = (target.flake.trim(), &target.host);

        match target.kind {
            SystemKind::NixOs | SystemKind::Darwin => format!("{flake}#{name}"),
            SystemKind::Home => {
                let (homes, package) = (target.kind.attr(), target.kind.build_attr());
                format!("{flake}#{homes}.\"{name}\"{package}")
            }
        }
    }

    pub const fn rebuild_program(self) -> &'static str {
        match self {
            Self::NixOs => "nixos-rebuild",
            Self::Darwin => "darwin-rebuild",
            // Home Manager needs no tool of its own on the machine.
            Self::Home => "nix",
        }
    }

    pub fn nh_features(self, exec: &Context, nh: &Path) -> NhFeatures {
        probe_nh(exec, nh, &[self.nh_subcommand(), "switch", "--help"])
    }

    pub fn review_args(
        self,
        dir: &Path,
        host: &str,
        mode: Mode,
        elevation: NhElevation<'_>,
    ) -> Vec<OsString> {
        let mut args = vec![
            arg(self.nh_subcommand()),
            arg(mode.verb()),
            arg(dir),
            arg("--hostname"),
            arg(host),
            arg("--ask"),
        ];

        args.extend(elevation.args());
        args
    }

    pub fn rebuild(self, run: &Exclusive, request: Rebuild<'_>) -> Outcome {
        match self {
            Self::NixOs => nixos::rebuild_as_root(run, request),
            Self::Darwin => darwin::rebuild_as_root(run, request),
            Self::Home => home::rebuild(run, request, Backups::Refuse),
        }
    }

    pub fn review(self, run: &Exclusive, target: &Target, mode: Mode, dir: &Path) -> Outcome {
        match self {
            Self::NixOs => run.watching_units(mode, || nixos::review(run, target, mode, dir)),
            Self::Darwin => darwin::review(run, target, mode, dir),
            Self::Home => run.watching_units(mode, || home::review(run, target, dir)),
        }
    }

    pub fn activate_generation(
        self,
        run: &Exclusive,
        generation: &Generation,
        mode: Mode,
    ) -> Outcome {
        match self {
            Self::NixOs => nixos::activate_generation(run, generation, mode),
            Self::Darwin => darwin::activate_generation(run, generation, mode),
            Self::Home => home::activate_generation(run, &generation.path),
        }
    }
}

pub(super) const fn module_kind(kind: SystemKind) -> ModuleKind {
    match kind {
        SystemKind::NixOs | SystemKind::Darwin => ModuleKind::System,
        SystemKind::Home => ModuleKind::Home,
    }
}

pub(super) fn probe_nh(exec: &Context, nh: &Path, help: &[&str]) -> NhFeatures {
    match exec.command(nh, help, NH_HELP_TIMEOUT) {
        Ok(captured) => NhFeatures::from_help(captured.stdout()),
        Err(error) => {
            log::warn!(
                "cannot ask {} for its options, assuming the oldest: {error}",
                nh.display()
            );
            NhFeatures::default()
        }
    }
}
