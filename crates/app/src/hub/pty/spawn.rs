use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use rustix_openpty::{Pty, openpty};

pub(super) fn spawn_in_pty(
    program: &OsStr,
    args: &[OsString],
    workdir: &Path,
    size: rustix::termios::Winsize,
) -> std::io::Result<(Child, File)> {
    use std::os::unix::process::CommandExt as _;

    if !workdir.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("the working directory {} does not exist", workdir.display()),
        ));
    }

    let Pty { controller, user } = openpty(None, Some(&size))?;

    let mut command = Command::new(program);
    command
        .args(args)
        .env("TERM", "xterm-256color")
        .env("NIX_PAGER", "cat")
        .stdin(Stdio::from(user.try_clone()?))
        .stdout(Stdio::from(user.try_clone()?))
        .stderr(Stdio::from(user))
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
    Ok((child, File::from(controller)))
}
