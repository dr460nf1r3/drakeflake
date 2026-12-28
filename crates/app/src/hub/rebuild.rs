use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::{NIX_FEATURES, Target};

use super::argv::{arg, echo};
use super::commit::commit_saved;
use super::console::Console;
use super::operations::{Exclusive, Operation, Outcome};
use super::pty::Visibility;
use super::rescue::record;
use super::system::System;
use super::{Hub, HubError, Mode, find_program, unapplied};

pub(super) const ACTIVATING: &str = "Activating the system (asks for administrator rights)…";

#[derive(Debug, Clone, Copy)]
pub(super) struct Rebuild<'a> {
    pub installable: &'a str,
    pub system: System,
    pub mode: Mode,
    pub flake_dir: &'a Path,
}

#[derive(Clone, Copy)]
struct BuildTarget<'a> {
    installable: &'a str,
    system: System,
    flake_dir: &'a Path,
}

#[derive(Debug, PartialEq, Eq)]
struct BuildRun {
    program: PathBuf,
    args: Vec<OsString>,
    cwd: PathBuf,
    out_link: PathBuf,
}

impl Exclusive {
    pub fn rebuild_with_review(&self, target: &Target, mode: Mode) -> Outcome {
        let Some(dir) = target.local_dir() else {
            self.console()
                .error("Reviewing a rebuild needs a local flake directory.");
            return Outcome::Failed;
        };

        self.note_mode(mode);
        self.built(System::from(target.kind).review(self, target, mode, &dir))
    }

    pub fn rebuild(&self, target: &Target, mode: Mode) -> Outcome {
        self.note_mode(mode);

        self.built(if mode == Mode::Vm {
            self.try_in_vm(target)
        } else {
            self.rebuild_with(target, mode, |request| {
                request.system.rebuild(self, request)
            })
        })
    }

    fn built(&self, outcome: Outcome) -> Outcome {
        if outcome.is_success() {
            self.hub().operations().unbuilt().note_built();
        }

        outcome
    }

    pub(super) fn rebuild_with(
        &self,
        target: &Target,
        mode: Mode,
        activate: impl FnOnce(Rebuild<'_>) -> Outcome,
    ) -> Outcome {
        let installable = System::installable(target);

        let Some(flake_dir) = target.local_dir().or_else(|| self.work_dir()) else {
            return Outcome::Failed;
        };

        let request = Rebuild {
            installable: &installable,
            system: System::from(target.kind),
            mode,
            flake_dir: &flake_dir,
        };

        if !mode.needs_root() {
            return match self.build(&installable, request.system, &flake_dir) {
                Ok(_) => Outcome::Succeeded,
                Err(failed) => failed,
            };
        }

        activate(request)
    }

    pub(super) fn build(
        &self,
        installable: &str,
        system: System,
        flake_dir: &Path,
    ) -> Result<PathBuf, Outcome> {
        let work_dir = self.work_dir().ok_or(Outcome::Failed)?;
        let rebuild = system.rebuild_program();

        let Some(run) = build_run(
            find_program("nh").filter(|_| system != System::Home),
            find_program(rebuild),
            BuildTarget {
                installable,
                system,
                flake_dir,
            },
            &work_dir,
        ) else {
            self.console()
                .error(format!("Neither nh nor {rebuild} is installed."));
            return Err(Outcome::Failed);
        };

        log::debug!("building with {}", run.program.display());
        self.console().log(echo(run.program.as_os_str(), &run.args));

        let built = self.stream_pty(run.program.as_os_str(), &run.args, &run.cwd);
        if !built.is_success() {
            return Err(built);
        }

        run.out_link.canonicalize().map_err(|err| {
            self.console()
                .error(format!("The build produced no system ({err})."));
            Outcome::Failed
        })
    }

    pub fn stream_command(&self, command: &[OsString], workdir: &Path) -> Outcome {
        self.run_command(command, workdir, Visibility::Shown)
    }

    pub fn stream_quiet(&self, announce: &str, command: &[OsString], workdir: &Path) -> Outcome {
        if !command.is_empty() {
            self.console().log(announce.to_owned());
        }

        self.run_command(command, workdir, Visibility::Quiet)
    }

    fn run_command(&self, command: &[OsString], workdir: &Path, visibility: Visibility) -> Outcome {
        let Some((program, args)) = command.split_first() else {
            self.console().error("Nothing to run.");
            return Outcome::Failed;
        };

        if visibility == Visibility::Quiet {
            return self.stream_pty_quiet(program, args, workdir);
        }

        self.console().log(echo(program, args));
        self.stream_pty(program, args, workdir)
    }

    pub(super) fn work_dir(&self) -> Option<PathBuf> {
        super::programs::build_dir()
            .map_err(|err| self.console().error(err.to_string()))
            .ok()
    }

    pub(super) fn in_work_dir(&self, job: impl FnOnce(&Path) -> Outcome) -> Outcome {
        self.work_dir().map_or(Outcome::Failed, |dir| job(&dir))
    }
}

pub fn start(hub: &Arc<Hub>, mode: Mode) -> Result<(), HubError> {
    let target = hub.target().ok_or(HubError::NoTarget)?;

    hub.spawn_exclusive(Operation::Rebuild, move |run| {
        if let Err(stopped) = run.confirm_host(&target, mode) {
            return stopped;
        }

        let outcome = run.rebuild(&target, mode);

        if outcome.is_success() {
            if mode.needs_root() {
                commit_saved(run, &target);
            }

            record::activated(run, &target, mode);
        }

        unapplied::ended(run, &target, mode, outcome);
        outcome
    })
}

pub(super) fn console_elevation(console: &Console) -> Option<drakeflake_file::Elevation> {
    let found = drakeflake_file::find_elevation(drakeflake_file::Prompt::TerminalAllowed);

    match &found {
        Some(drakeflake_file::Elevation::Pkexec(_) | drakeflake_file::Elevation::MacDialog(_)) => {}
        Some(other) => console.warn(format!(
            "No setuid pkexec on this system. Using {} instead. If it asks for your password here, answer in the bar above the output.",
            other.name()
        )),
        None => console.warn(
            "No way to get administrator rights: neither a setuid pkexec, run0 nor sudo was found.",
        ),
    }

    found
}

fn build_run(
    nh: Option<PathBuf>,
    rebuild: Option<PathBuf>,
    target: BuildTarget<'_>,
    work_dir: &Path,
) -> Option<BuildRun> {
    let out_link = work_dir.join("result");

    if let Some(nh) = nh {
        return Some(BuildRun {
            program: nh,
            args: vec![
                arg(target.system.nh_subcommand()),
                arg("build"),
                arg(target.installable),
                arg("--out-link"),
                arg(&out_link),
            ],
            cwd: target.flake_dir.to_path_buf(),
            out_link,
        });
    }

    if target.system == System::Home {
        let build = NIX_FEATURES.iter().map(arg).chain([
            arg("build"),
            arg(target.installable),
            arg("--out-link"),
        ]);

        return rebuild.map(|nix| BuildRun {
            program: nix,
            args: build.chain([arg(&out_link)]).collect(),
            cwd: target.flake_dir.to_path_buf(),
            out_link,
        });
    }

    // The rebuild tools drop ./result into their cwd. A local installable is absolute anyway.
    rebuild.map(|rebuild| BuildRun {
        program: rebuild,
        args: vec![arg("build"), arg("--flake"), arg(target.installable)],
        cwd: work_dir.to_path_buf(),
        out_link,
    })
}

#[cfg(test)]
mod tests;
