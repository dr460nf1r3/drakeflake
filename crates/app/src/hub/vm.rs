//! The configuration of a host, started as a throwaway QEMU machine that shares the store of this one.

use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::Target;

use super::argv::{arg, echo};
use super::console::Console;
use super::images::{build_args, image_target};
use super::listing::{list, readable};
use super::operations::{Exclusive, Operation, Outcome};
use super::{Hub, HubError, terminal};

/// What `virtualisation.memorySize` and `virtualisation.cores` give when nobody sets them. A desktop needs more.
/// QEMU refuses to start when `-m` and the memory that virtiofs shares have different sizes.
const DEFAULTS: [(&str, &str); 3] = [
    ("-m 1024 ", "-m 4096"),
    (
        "-object memory-backend-memfd,id=mem0,size=1024M,",
        "-object memory-backend-memfd,id=mem1,size=4096M,share=on -machine memory-backend=mem1",
    ),
    ("-smp 1 ", "-smp 2"),
];

#[derive(Debug, PartialEq, Eq)]
struct Start {
    command: Vec<OsString>,
    in_terminal: bool,
}

impl Exclusive {
    pub(super) fn try_in_vm(&self, target: &Target) -> Outcome {
        self.build_vm(target)
            .and_then(|(vm, disk)| {
                start_vm(self.console(), &vm, &disk).map_err(|error| {
                    self.console()
                        .error(format!("Could not start the VM: {error}"));
                    Outcome::Failed
                })
            })
            .map_or_else(
                |stopped| stopped,
                |()| {
                    self.console().log(format!(
                        "The VM of {} is starting. Its disk is empty and is dropped at the next start.",
                        target.host
                    ));
                    Outcome::Succeeded
                },
            )
    }

    /// The built VM and the file for its disk.
    fn build_vm(&self, target: &Target) -> Result<(PathBuf, PathBuf), Outcome> {
        let failed = |error: String| {
            self.console().error(error);
            Outcome::Failed
        };

        let installable = target
            .installable(".config.system.build.vm")
            .map_err(|error| failed(error.to_string()))?;

        let dir = drakeflake_fs::cache_dir()
            .map_err(|error| failed(error.to_string()))?
            .join("vm");

        std::fs::create_dir_all(&dir)
            .map_err(|error| failed(format!("Cannot create {}: {error}", dir.display())))?;

        let cwd = target
            .local_dir()
            .or_else(|| self.work_dir())
            .ok_or(Outcome::Failed)?;

        let link = dir.join(target.host.as_str());
        let args = build_args(&installable, &link);

        self.console()
            .log(format!("Building the VM of {}…", target.host));
        self.console().log(echo(OsStr::new("nix"), &args));

        let built = self.stream_pty(OsStr::new("nix"), &args, &cwd);

        if built.is_success() {
            Ok((link, dir.join(format!("{}.qcow2", target.host))))
        } else {
            Err(built)
        }
    }
}

pub fn start(hub: &Arc<Hub>, host: Option<&str>) -> Result<(), HubError> {
    let target = image_target(hub.session(), host)?;

    hub.spawn_exclusive(Operation::Vm, move |run| run.try_in_vm(&target))
}

fn start_vm(console: &Console, vm: &Path, disk: &Path) -> Result<(), String> {
    match std::fs::remove_file(disk) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            return Err(format!("cannot remove {}: {error}", disk.display()));
        }
        _ => {}
    }

    let script = run_script(vm).ok_or("the build has no start script")?;
    let text = std::fs::read_to_string(&script).map_err(|error| error.to_string())?;
    let start = start_for(&script, &text, disk);

    log::debug!("starting the VM: {:?}", start.command);

    if start.in_terminal {
        terminal::open(&terminal::wait_after(&terminal::command_line(
            &start.command,
        )))
    } else {
        terminal::spawn_watched(console, &start.command, &disk.with_extension("log"))
    }
    .map_err(|error| error.to_string())
}

fn run_script(vm: &Path) -> Option<PathBuf> {
    let bin = vm.join("bin");

    readable(list(&bin)?, &bin)
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name()
                .and_then(OsStr::to_str)
                .is_some_and(|name| name.starts_with("run-") && name.ends_with("-vm"))
        })
}

fn start_for(script: &Path, text: &str, disk: &Path) -> Start {
    let options: Vec<&str> = DEFAULTS
        .iter()
        .filter(|(default, _)| text.contains(default))
        .map(|(_, better)| *better)
        .collect();

    let mut image = arg("NIX_DISK_IMAGE=");
    image.push(disk);

    Start {
        command: vec![
            arg("env"),
            image,
            arg(format!("QEMU_OPTS={}", options.join(" "))),
            arg(script),
        ],
        in_terminal: text.contains("-nographic"),
    }
}

#[cfg(test)]
mod tests;
