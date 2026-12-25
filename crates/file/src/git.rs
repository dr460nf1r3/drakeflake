use core::time::Duration;
use std::ffi::OsStr;
use std::path::Path;

use drakeflake_exec::{Context, Invocation};
use log::{debug, error};

use crate::error::FileError;
use crate::paths::raw_file_name_of;

const GIT_TIMEOUT: Duration = Duration::from_secs(20);

/// Intent-to-add makes the flake see the file without staging its content.
pub fn git_track(exec: &Context, managed: &Path) -> Result<(), FileError> {
    let parent = managed.parent().ok_or(FileError::NoOutputDirectory)?;
    let name = raw_file_name_of(managed);
    let args = [
        OsStr::new("-C"),
        parent.as_os_str(),
        OsStr::new("add"),
        OsStr::new("--intent-to-add"),
        OsStr::new("--"),
        name,
    ];

    let captured = exec.run(Invocation::new("git", args, GIT_TIMEOUT).env("LC_ALL", "C"))?;

    if captured.success() {
        debug!(
            "git add --intent-to-add {} in {}",
            Path::new(name).display(),
            parent.display()
        );
        Ok(())
    } else {
        let message = captured.stderr().trim();
        error!(
            "cannot git add {} in {}: {message}",
            Path::new(name).display(),
            parent.display()
        );
        Err(FileError::Git(message.to_owned()))
    }
}

#[cfg(test)]
mod tests;
