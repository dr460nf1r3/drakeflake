use core::sync::atomic::{AtomicBool, Ordering};
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::sync::Arc;

use drakeflake_exec::LineSink;
use drakeflake_file::Elevation;
use drakeflake_flake::Target;

use super::nixos::rebuild_tool_command;
use super::{REVIEW_NEEDS_NH, System};
use crate::hub::argv::arg;
use crate::hub::generations::{CURRENT_SYSTEM, Generation};
use crate::hub::operations::{Exclusive, Outcome};
use crate::hub::rebuild::{ACTIVATING, Rebuild, console_elevation};
use crate::hub::{Mode, find_program, find_root_program, in_store};

pub(super) const DARWIN_SYSTEM_PROFILE: &str = "/nix/var/nix/profiles/system";

pub(super) const DARWIN_SWITCH_SCRIPT: &str = "export HOME=/var/root; nix=\"$1\"; system=\"$2\"; profile=\"$3\"; \"$nix\" --extra-experimental-features nix-command build --no-link --profile \"$profile\" \"$system\" && \"$system/sw/bin/darwin-rebuild\" activate";

const DARWIN_CONFIRM_SCRIPT: &str = "printf 'Apply the config?'; read -r answer; case \"$answer\" in [yY]) echo 'Applying.' ;; *) echo 'Not applying.' ;; esac";

fn ensure_switch(run: &Exclusive, mode: Mode) -> bool {
    let only_switch = mode == Mode::Switch;

    if !only_switch {
        run.console()
            .error("nix-darwin hosts can only be switched.");
    }

    only_switch
}

pub(super) fn rebuild_as_root(run: &Exclusive, request: Rebuild<'_>) -> Outcome {
    let Rebuild {
        installable,
        system,
        mode,
        flake_dir,
    } = request;

    if !ensure_switch(run, mode) {
        return Outcome::Failed;
    }

    if find_program("nh").is_some() {
        let built = match run.build(installable, system, flake_dir) {
            Ok(built) => built,
            Err(failed) => return failed,
        };

        return activate(run, &built, flake_dir);
    }

    let Some(elevation) = console_elevation(run.console()) else {
        return Outcome::Failed;
    };

    let rebuild = match find_root_program(system.rebuild_program()) {
        Ok(rebuild) => rebuild,
        Err(error) => {
            run.console().error(error.to_string());
            return Outcome::Failed;
        }
    };

    let command = rebuild_tool_command(&elevation, &rebuild, mode, installable);
    run.stream_command(&command, flake_dir)
}

pub(super) fn review(run: &Exclusive, target: &Target, mode: Mode, dir: &Path) -> Outcome {
    if !ensure_switch(run, mode) {
        return Outcome::Failed;
    }

    let Some(nh) = find_program("nh") else {
        run.console().error(REVIEW_NEEDS_NH.to_owned());
        return Outcome::Failed;
    };

    let installable = format!("{}#{}", target.flake.trim(), target.host);
    let system = System::Darwin;
    let built = match run.build(&installable, system, dir) {
        Ok(built) => built,
        Err(failed) => return failed,
    };

    if !system.nh_features(run.nix().context(), &nh).diff {
        run.console()
            .log("Changes from the running system to the rebuilt one:");
        let shown = run.diff_systems(Path::new(CURRENT_SYSTEM), &built);
        if !shown.is_success() {
            return shown;
        }
    }

    let confirmed = confirm(run, dir);

    if !confirmed.is_success() {
        return confirmed;
    }

    activate(run, &built, dir)
}

/// The script exits 0 for a no too, because a failed program is reported as an error.
pub(super) fn confirm(run: &Exclusive, dir: &Path) -> Outcome {
    let agreed = Arc::new(AtomicBool::new(false));
    let answer = Arc::clone(&agreed);
    let tap = LineSink::new(move |line| {
        if line == "Applying." {
            answer.store(true, Ordering::Relaxed);
        }
    });

    let asked = run.stream_pty_lines(
        OsStr::new("sh"),
        &[arg("-c"), arg(DARWIN_CONFIRM_SCRIPT)],
        dir,
        tap,
    );

    if asked.is_success() && !agreed.load(Ordering::Relaxed) {
        return Outcome::Cancelled;
    }

    asked
}

pub(super) fn activate_generation(run: &Exclusive, generation: &Generation, mode: Mode) -> Outcome {
    if !ensure_switch(run, mode) {
        return Outcome::Failed;
    }

    let rebuild = match find_root_program(System::Darwin.rebuild_program()) {
        Ok(rebuild) => rebuild,
        Err(error) => {
            run.console().error(error.to_string());
            return Outcome::Failed;
        }
    };

    let Some(elevation) = console_elevation(run.console()) else {
        return Outcome::Failed;
    };

    let command = switch_generation_command(&elevation, &rebuild, generation.id);
    run.in_work_dir(|dir| {
        run.stream_quiet(
            &format!(
                "Switching to generation {} (asks for administrator rights)…",
                generation.id
            ),
            &command,
            dir,
        )
    })
}

pub(super) fn switch_generation_command(
    elevation: &Elevation,
    rebuild: &Path,
    id: u32,
) -> Vec<OsString> {
    let mut command = elevation.prefix();
    command.extend([
        arg(rebuild),
        arg("--switch-generation"),
        arg(id.to_string()),
    ]);
    command
}

fn activate(run: &Exclusive, system: &Path, workdir: &Path) -> Outcome {
    let Some(elevation) = console_elevation(run.console()) else {
        return Outcome::Failed;
    };

    let programs = find_root_program("nix").and_then(|nix| Ok((nix, in_store(system)?)));
    let (nix, built) = match programs {
        Ok(programs) => programs,
        Err(error) => {
            run.console().error(error.to_string());
            return Outcome::Failed;
        }
    };

    let command = activation_command(&elevation, &nix, &built);
    run.stream_quiet(ACTIVATING, &command, workdir)
}

pub(super) fn activation_command(
    elevation: &Elevation,
    nix: &Path,
    system: &Path,
) -> Vec<OsString> {
    let mut command = elevation.prefix();
    command.extend([
        arg("/bin/sh"),
        arg("-c"),
        arg(DARWIN_SWITCH_SCRIPT),
        arg("sh"),
        arg(nix),
        arg(system),
        arg(DARWIN_SYSTEM_PROFILE),
    ]);
    command
}
