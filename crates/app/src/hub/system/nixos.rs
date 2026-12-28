use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_closure::SYSTEM_PROFILE;
use drakeflake_exec::{LineSink, unix_now};
use drakeflake_file::Elevation;
use drakeflake_flake::Target;
use drakeflake_plan::guard::{WAIT, WAITING};

use super::{NhElevation, REVIEW_NEEDS_NH, System, probe_nh};
use crate::hub::argv::{arg, echo};
use crate::hub::generations::Generation;
use crate::hub::operations::{Exclusive, Outcome};
use crate::hub::rebuild::{Rebuild, console_elevation};
use crate::hub::{Mode, SystemMsg, find_program, find_root_program, helper_path};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Confirm {
    Ask,
    Skip,
}

/// nh lists what changes when it builds, so without it the question would come blind.
pub(super) fn review(run: &Exclusive, target: &Target, mode: Mode, dir: &Path) -> Outcome {
    let Some(nh) = find_program("nh") else {
        run.console().error(REVIEW_NEEDS_NH.to_owned());
        return Outcome::Failed;
    };

    let Some(helper) = helper_path() else {
        return run.watching_units(mode, || review_without_helper(run, &nh, target, mode, dir));
    };

    let request = Rebuild {
        installable: &System::installable(target),
        system: System::NixOs,
        mode,
        flake_dir: dir,
    };

    build_and_activate(run, &helper, request, Confirm::Ask)
}

fn review_without_helper(
    run: &Exclusive,
    nh: &Path,
    target: &Target,
    mode: Mode,
    dir: &Path,
) -> Outcome {
    let elevation = console_elevation(run.console());
    let args = System::NixOs.review_args(
        dir,
        target.host.as_str(),
        mode,
        NhElevation {
            program: elevation.as_ref().map(Elevation::program),
            features: probe_nh(run.nix().context(), nh, &["os", mode.verb(), "--help"]),
        },
    );

    run.console().log(echo(OsStr::new("nh"), &args));
    run.stream_pty(nh.as_os_str(), &args, dir)
}

pub(super) fn rebuild_as_root(run: &Exclusive, request: Rebuild<'_>) -> Outcome {
    let helper = helper_path();
    log::debug!("privileged helper {helper:?}");

    let Some(helper) = helper else {
        if request.mode == Mode::Guard {
            run.console()
                .error("The safety timer needs the privileged helper. Install the packaged app.");
            return Outcome::Failed;
        }

        run.console().warn(
            "The privileged helper was not found. The rebuild tool asks for your password."
                .to_owned(),
        );
        return run.watching_units(request.mode, || rebuild_without_helper(run, request));
    };

    build_and_activate(run, &helper, request, Confirm::Skip)
}

fn build_and_activate(
    run: &Exclusive,
    helper: &Path,
    request: Rebuild<'_>,
    confirm: Confirm,
) -> Outcome {
    let Some(elevation) = console_elevation(run.console()) else {
        return Outcome::Failed;
    };

    let system = match run.build(request.installable, System::NixOs, request.flake_dir) {
        Ok(system) => system,
        Err(failed) => return failed,
    };

    if confirm == Confirm::Ask
        && let Err(stopped) = run.ask(question(request.mode).to_owned())
    {
        return stopped;
    }

    let command = activation_command(&elevation, helper, request.mode, &system);
    let announce = announcement("the system", request.mode, &elevation);

    run.in_work_dir(|dir| {
        run.watching_units(request.mode, || {
            run.console().log(announce);

            if request.mode == Mode::Guard {
                activate_guarded(run, &command, dir)
            } else {
                run.stream_helper(&command, dir, None)
            }
        })
    })
}

pub(super) const fn question(mode: Mode) -> &'static str {
    match mode {
        Mode::Boot => "Start the new system from the next boot on?",
        Mode::Test => "Run the new system until the next boot?",
        Mode::Save | Mode::Build | Mode::Vm | Mode::Guard | Mode::Switch => {
            "Switch to the new system?"
        }
    }
}

pub(super) fn announcement(what: &str, mode: Mode, elevation: &Elevation) -> String {
    let asks = asks(Some(elevation));

    if mode == Mode::Boot {
        format!("Making {what} the default at boot ({asks})…")
    } else {
        format!("Activating {what} ({asks})…")
    }
}

/// systemd gives polkit 25 seconds to answer, and no setting changes that.
pub(super) const fn asks(elevation: Option<&Elevation>) -> &'static str {
    match elevation {
        Some(Elevation::Run0(_)) => "run0 waits 25 seconds for your password",
        Some(Elevation::Pkexec(_) | Elevation::Sudo(_) | Elevation::MacDialog(_)) | None => {
            "asks for administrator rights"
        }
    }
}

pub(super) fn activate_guarded(run: &Exclusive, command: &[OsString], dir: &Path) -> Outcome {
    let hub = Arc::clone(run.hub());
    let tap = LineSink::new(move |line| {
        if line.contains(WAITING) {
            // The helper reads only the letters, and ssh may have asked for a whole word before.
            hub.operations().pty().expect(false, false);
            let wait = i64::try_from(WAIT.as_secs()).unwrap_or_default();
            hub.mail()
                .system
                .post(SystemMsg::GuardWaits(unix_now() + wait));
        }
    });

    run.stream_helper(command, dir, Some(tap))
}

pub(super) fn activation_command(
    elevation: &Elevation,
    helper: &Path,
    mode: Mode,
    system: &Path,
) -> Vec<OsString> {
    let mut command = elevation.prefix();
    command.extend([arg(helper), arg("activate"), arg(mode.verb()), arg(system)]);
    command
}

fn rebuild_without_helper(run: &Exclusive, request: Rebuild<'_>) -> Outcome {
    let Rebuild {
        installable,
        system,
        mode,
        flake_dir,
    } = request;

    let elevation = console_elevation(run.console());
    let rebuild = system.rebuild_program();

    let (program, args): (PathBuf, Vec<OsString>) = if let Some(nh) = find_program("nh") {
        let mut args = vec![
            arg(system.nh_subcommand()),
            arg(mode.verb()),
            arg(installable),
        ];

        let features = system.nh_features(run.nix().context(), &nh);
        log::debug!("rebuilding with {}, nh supports {features:?}", nh.display());

        args.extend(
            NhElevation {
                program: elevation.as_ref().map(Elevation::program),
                features,
            }
            .args(),
        );

        (nh, args)
    } else {
        match (find_root_program(rebuild), &elevation) {
            (Ok(rebuild), Some(elevation)) => {
                let command = rebuild_tool_command(elevation, &rebuild, mode, installable);
                return run.stream_command(&command, flake_dir);
            }
            (Err(error), _) => log::warn!("{rebuild} cannot run as root: {error}"),
            (Ok(_), None) => log::warn!("no way to get root for {rebuild}"),
        }

        run.console().error(format!(
            "Neither nh nor {rebuild} with a way to get root is available."
        ));
        return Outcome::Failed;
    };

    run.console().log(echo(program.as_os_str(), &args));
    run.stream_pty(program.as_os_str(), &args, flake_dir)
}

pub(super) fn rebuild_tool_command(
    elevation: &Elevation,
    rebuild: &Path,
    mode: Mode,
    installable: &str,
) -> Vec<OsString> {
    let mut command = elevation.prefix();
    command.extend([
        arg(rebuild),
        arg(mode.verb()),
        arg("--flake"),
        arg(installable),
    ]);
    command
}

pub(super) fn activate_generation(run: &Exclusive, generation: &Generation, mode: Mode) -> Outcome {
    if mode == Mode::Switch
        && helper_path().is_none()
        && let Some(nh) = find_program("nh")
    {
        return rollback(run, &nh, generation);
    }

    // By its link the helper selects the generation itself.
    let link = format!("{SYSTEM_PROFILE}-{}-link", generation.id);
    let what = format!("generation {}", generation.id);
    activate(run, &what, mode, Path::new(&link))
}

pub fn activate_specialisation(run: &Exclusive, generation: &Generation, name: &str) -> Outcome {
    let system = generation.path.join("specialisation").join(name);

    activate(run, &format!("specialisation {name}"), Mode::Test, &system)
}

fn activate(run: &Exclusive, what: &str, mode: Mode, system: &Path) -> Outcome {
    let Some(helper) = helper_path() else {
        run.console()
            .error("The privileged helper is not available. Install the packaged app.");
        return Outcome::Failed;
    };

    let Some(elevation) = console_elevation(run.console()) else {
        return Outcome::Failed;
    };

    log::debug!("activating through {}", helper.display());
    let announce = announcement(what, mode, &elevation);
    let command = activation_command(&elevation, &helper, mode, system);

    run.console().log(announce);
    run.in_work_dir(|dir| run.watching_units(mode, || run.stream_helper(&command, dir, None)))
}

fn rollback(run: &Exclusive, nh: &Path, generation: &Generation) -> Outcome {
    log::debug!("switching with {}", nh.display());

    let elevation = console_elevation(run.console());
    let args = rollback_args(
        generation.id,
        NhElevation {
            program: elevation.as_ref().map(Elevation::program),
            features: probe_nh(run.nix().context(), nh, &["os", "rollback", "--help"]),
        },
    );

    let announce = format!(
        "Switching to generation {} ({})…",
        generation.id,
        asks(elevation.as_ref())
    );

    let mut command = vec![arg(nh)];
    command.extend(args);

    run.in_work_dir(|dir| {
        run.watching_units(Mode::Switch, || run.stream_quiet(&announce, &command, dir))
    })
}

pub(super) fn rollback_args(id: u32, elevation: NhElevation<'_>) -> Vec<OsString> {
    let mut args = vec![
        arg(System::NixOs.nh_subcommand()),
        arg("rollback"),
        arg("--to"),
        arg(id.to_string()),
    ];

    args.extend(elevation.args());
    args
}
