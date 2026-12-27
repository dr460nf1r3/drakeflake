//! One polkit action per subcommand, matched on argv[1], and the helper never returns pkexec's own codes 126 and 127.

mod activate;
mod apply;
mod error;
mod exec;
mod guard;
mod lock;
#[cfg(target_os = "linux")]
mod scan;
mod secure;

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use error::HelperError;

const MAX_INPUT_BYTES: u64 = 4 * 1024 * 1024;
const SYSTEM_PROFILE: &str = "/nix/var/nix/profiles/system";

const USAGE: &str = "usage: drakeflake-helper apply | activate <switch|boot|test|guard> <store-path> | install-lock <flake-dir> <lock-file> | scan-ephemeral [<btrfs-subvolume>]";

fn main() -> ExitCode {
    // pkexec keeps the caller's umask, and root's files must never be writable by others.
    rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o022));

    let result = utf8_args(std::env::args_os().skip(1)).map_or(Err(HelperError::Usage), |args| {
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();

        dispatch(&refs)
    });

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // The guard has said why, and the unit and its caller both end here.
            if !matches!(error, HelperError::WentBack) {
                note(&error.to_string());
            }

            ExitCode::from(error.exit_code())
        }
    }
}

/// The caller chooses argv, so bytes that are not UTF-8 are a usage error, not a panic.
fn utf8_args(args: impl Iterator<Item = OsString>) -> Option<Vec<String>> {
    args.map(|arg| arg.into_string().ok()).collect()
}

fn dispatch(args: &[&str]) -> Result<(), HelperError> {
    match args {
        ["apply"] => apply::apply(),
        ["activate", "guard", system] => guard::start(Path::new(system)),
        // Started by the line above, in a unit of its own.
        ["guard", system, previous] => guard::guard(Path::new(system), Path::new(previous)),
        ["activate", mode, system] => activate::activate(mode, Path::new(system)),
        ["install-lock", dir, lock_file] => {
            lock::install_lock(Path::new(dir), Path::new(lock_file), lock::caller_uid())
        }
        #[cfg(target_os = "linux")]
        ["scan-ephemeral"] => scan::scan_ephemeral(None),
        #[cfg(target_os = "linux")]
        ["scan-ephemeral", subvolume] => scan::scan_ephemeral(Some(subvolume)),
        #[cfg(not(target_os = "linux"))]
        ["scan-ephemeral", ..] => Err(HelperError::ScanFailed(error::ScanFailure::NotLinux)),
        _ => Err(HelperError::Usage),
    }
}

fn note(message: &str) {
    // Nothing else can report a broken stderr.
    writeln!(std::io::stderr(), "drakeflake-helper: {message}").ok();
}
