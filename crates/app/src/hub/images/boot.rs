use core::fmt;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::Nix;

use super::super::argv::{arg, echo};
use super::super::services::Services;
use super::super::session::Session;
use super::super::{Hub, HubError, find_program, terminal, try_package};

const VM_MEMORY_MIB: &str = "4096";
const VM_CPUS: &str = "2";

#[derive(Debug)]
enum BootError {
    Hub(HubError),
    BuildQemu(try_package::BuildError),
    NoQemu(String),
    Cache(drakeflake_fs::DirsError),
    Launch(terminal::LaunchError),
}

impl fmt::Display for BootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hub(error) => error.fmt(f),
            Self::BuildQemu(error) => error.fmt(f),
            Self::NoQemu(name) => write!(f, "QEMU has no {name}"),
            Self::Cache(error) => error.fmt(f),
            Self::Launch(error) => error.fmt(f),
        }
    }
}

pub fn start_image(owner: &Arc<Hub>, file: PathBuf, format: String) {
    owner.spawn_background("image-start", move |hub, nix| {
        match boot_image(hub.services(), nix, &file, &format) {
            Ok(()) => log::info!("starting image {} in a VM", file.display()),
            Err(error) => {
                log::error!("cannot start image {}: {error}", file.display());
                hub.log_error(format!("Could not start the image: {error}"));
            }
        }
    });
}

fn boot_image(
    services: Services<'_>,
    nix: &Nix,
    file: &Path,
    format: &str,
) -> Result<(), BootError> {
    let mut command = vm_command(&qemu(services, nix)?, file);
    if is_efi_format(format) {
        if let Some(firmware) = ovmf(services.session, nix) {
            command.extend([arg("-bios"), arg(firmware)]);
        } else {
            log::warn!(
                "no UEFI firmware (OVMF) found: booting {} without it",
                file.display()
            );
        }
    }

    if let Some((program, args)) = command.split_first() {
        services.console.log(echo(program, args));
    }

    let output = drakeflake_fs::cache_dir()
        .map_err(BootError::Cache)?
        .join("image-vm.log");

    terminal::spawn_watched(services.console, &command, &output).map_err(BootError::Launch)
}

fn qemu(services: Services<'_>, nix: &Nix) -> Result<PathBuf, BootError> {
    let name = format!("qemu-system-{}", std::env::consts::ARCH);
    if let Some(path) = find_program(&name) {
        log::debug!("qemu: {}", path.display());
        return Ok(path);
    }

    let target = services
        .session
        .target()
        .ok_or(BootError::Hub(HubError::NoTarget))?;

    log::debug!("{name} not on PATH: building qemu_kvm");
    let built = {
        let _activity = services.console.activity("qemu", "Getting QEMU…");

        try_package::build_tool(nix, &target, "qemu_kvm")
    };

    built
        .map_err(BootError::BuildQemu)?
        .into_iter()
        .map(|path| path.join("bin").join(&name))
        .find(|path| path.is_file())
        .ok_or_else(|| BootError::NoQemu(name.clone()))
}

fn ovmf(session: &Session, nix: &Nix) -> Option<PathBuf> {
    let target = session.target()?;
    try_package::build_tool(nix, &target, "OVMF.fd")
        .inspect_err(|error| log::warn!("cannot build OVMF: {error}"))
        .ok()?
        .into_iter()
        .flat_map(|path| [path.join("FV/OVMF.fd"), path.join("OVMF.fd")])
        .find(|path| path.is_file())
}

fn is_efi_format(format: &str) -> bool {
    format == "efi" || format.ends_with("-efi")
}

fn vm_command(qemu: &Path, file: &Path) -> Vec<OsString> {
    let mut command = vec![
        arg(qemu),
        arg("-enable-kvm"),
        arg("-m"),
        arg(VM_MEMORY_MIB),
        arg("-smp"),
        arg(VM_CPUS),
        arg("-name"),
        arg("DrakeFlake image"),
    ];

    let is_iso = file
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("iso"));

    if is_iso {
        command.extend([arg("-cdrom"), arg(file)]);
    } else {
        command.extend([arg("-drive"), drive(file)]);
    }

    command
}

fn drive(file: &Path) -> OsString {
    use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};

    let mut value = b"file=".to_vec();
    for &byte in file.as_os_str().as_bytes() {
        if byte == b',' {
            value.push(b',');
        }

        value.push(byte);
    }

    value.extend_from_slice(b",snapshot=on");
    OsString::from_vec(value)
}

#[cfg(test)]
mod tests;
