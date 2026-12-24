use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::path::Path;
use std::process::{Child, Command, Stdio};

#[derive(Debug)]
struct StageError {
    stage: &'static str,
    source: std::io::Error,
}

impl core::fmt::Display for StageError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}: {}", self.stage, self.source)
    }
}

impl core::error::Error for StageError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(&self.source)
    }
}

#[cfg(target_os = "linux")]
pub(super) fn open_master() -> std::io::Result<std::os::fd::OwnedFd> {
    use rustix::pty::{OpenptFlags, openpt};

    Ok(openpt(
        OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC,
    )?)
}

#[cfg(not(target_os = "linux"))]
pub(super) fn open_master() -> std::io::Result<std::os::fd::OwnedFd> {
    use rustix::pty::{OpenptFlags, openpt};

    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY)?;
    rustix::io::fcntl_setfd(&master, rustix::io::FdFlags::CLOEXEC)?;
    Ok(master)
}

fn stage_error(stage: &'static str, err: impl Into<std::io::Error>) -> std::io::Error {
    let source = err.into();
    std::io::Error::new(source.kind(), StageError { stage, source })
}

fn share(slave: &File) -> std::io::Result<File> {
    slave
        .try_clone()
        .map_err(|err| stage_error("share a terminal", err))
}

pub(super) fn spawn_in_pty(
    program: &OsStr,
    args: &[OsString],
    workdir: &Path,
    size: rustix::termios::Winsize,
) -> std::io::Result<(Child, File)> {
    use std::os::unix::ffi::OsStrExt as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    use std::os::unix::process::CommandExt as _;

    use rustix::pty::{grantpt, ptsname, unlockpt};

    if !workdir.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("the working directory {} does not exist", workdir.display()),
        ));
    }

    let master = open_master().map_err(|err| stage_error("open a terminal master", err))?;
    grantpt(&master).map_err(|err| stage_error("grant a terminal", err))?;
    unlockpt(&master).map_err(|err| stage_error("unlock a terminal", err))?;
    let name = ptsname(&master, Vec::new()).map_err(|err| stage_error("name a terminal", err))?;
    let slave = File::options()
        .read(true)
        .write(true)
        .custom_flags(rustix::fs::OFlags::NOCTTY.bits().cast_signed())
        .open(Path::new(OsStr::from_bytes(name.to_bytes())))
        .map_err(|err| stage_error("open a terminal slave", err))?;

    rustix::termios::tcsetwinsize(&slave, size)
        .map_err(|err| stage_error("size a terminal", err))?;

    let mut command = Command::new(program);
    command
        .args(args)
        .env("TERM", "xterm-256color")
        .env("NIX_PAGER", "cat")
        .stdin(Stdio::from(share(&slave)?))
        .stdout(Stdio::from(share(&slave)?))
        .stderr(Stdio::from(slave))
        .current_dir(workdir);

    #[expect(
        unsafe_code,
        reason = "pre_exec in the child between fork and exec: only async-signal-safe calls"
    )]
    // SAFETY: only async-signal-safe syscalls run between fork and exec:
    // a new session, then the pseudo-terminal (stdin) as its controlling tty.
    unsafe {
        command.pre_exec(|| {
            rustix::process::setsid()?;
            rustix::process::ioctl_tiocsctty(rustix::stdio::stdin())?;
            Ok(())
        });
    }

    let child = command.spawn()?;
    Ok((child, File::from(master)))
}
