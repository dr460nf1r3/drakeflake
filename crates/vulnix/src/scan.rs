use core::time::Duration;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use drakeflake_exec::{Context, Invocation};

use crate::error::VulnixError;
use crate::report::{Report, parse};

/// The first run downloads and indexes the CVEs of six years.
const TIMEOUT: Duration = Duration::from_mins(30);
const SYSTEM: &str = "/run/current-system";
/// The exit codes of vulnix without and with a finding.
const DONE: [i32; 2] = [0, 2];

#[must_use = "only looks up the path"]
pub fn running_system() -> Option<PathBuf> {
    Path::new(SYSTEM).canonicalize().ok()
}

/// `data` is the folder where vulnix keeps the downloaded CVEs.
pub fn scan(
    exec: &Context,
    vulnix: &Path,
    system: PathBuf,
    data: &Path,
    now: i64,
) -> Result<Report, VulnixError> {
    let args = [
        OsStr::new("--closure"),
        OsStr::new("--json"),
        OsStr::new("--show-description"),
        OsStr::new("--cache-dir"),
        data.as_os_str(),
        system.as_os_str(),
    ];

    let answer = exec
        .run(Invocation::new(vulnix, args, TIMEOUT).failure(log::Level::Debug))
        .map_err(VulnixError::Run)?;

    if !answer.code().is_some_and(|code| DONE.contains(&code)) {
        let last = answer.stderr().trim().lines().next_back();
        return Err(VulnixError::Vulnix(
            last.unwrap_or("it printed no reason").to_owned(),
        ));
    }

    Ok(Report {
        packages: parse(answer.stdout()).map_err(VulnixError::BadAnswer)?,
        system,
        scanned_at: now,
    })
}

#[cfg(test)]
mod tests;
